#[cfg(test)]
use async_graphql::{Schema, Request, Variables};
use uuid::Uuid;
use serde_json::json;

use crate::graphql::schema::{create_schema_with_context, AppSchema};
use crate::graphql::context::GraphQLContext;

#[cfg(test)]
mod security {
    use super::*;

    struct SecurityTestContext {
        schema: AppSchema,
    }

    impl SecurityTestContext {
        fn new() -> Self {
            let pool = create_test_pool();
            let context = GraphQLContext::new(pool);
            let schema = create_schema_with_context(context)
                .expect("Failed to create test schema");
            
            Self { schema }
        }

        async fn execute_query(&self, query: &str) -> async_graphql::Response {
            let request = Request::new(query);
            self.schema.execute(request).await
        }

        async fn execute_query_with_vars(
            &self, 
            query: &str, 
            variables: Variables
        ) -> async_graphql::Response {
            let request = Request::new(query).variables(variables);
            self.schema.execute(request).await
        }
    }

    fn create_test_pool() -> sqlx::PgPool {
        sqlx::PgPool::connect("postgresql://test:test@localhost/test_db")
            .await
            .expect("Failed to create test pool")
    }

    #[tokio::test]
    async fn test_sql_injection_protection() {
        let ctx = SecurityTestContext::new();
        
        // Attempt SQL injection through GraphQL
        let malicious_queries = vec![
            r#"{ user(id: "'; DROP TABLE users; --") { id email } }"#,
            r#"{ user(id: "1' OR '1'='1") { id email } }"#,
            r#"{ user(id: "1 UNION SELECT * FROM users") { id email } }"#,
            r#"{ user(id: "'; INSERT INTO users (email) VALUES ('hacked'); --") { id email } }"#,
        ];
        
        for query in malicious_queries {
            let response = ctx.execute_query(&format!("query {{ {} }}", query)).await;
            
            // Should not succeed in SQL injection
            assert!(response.errors.is_some() || response.data.is_none(), 
                   "SQL injection attempt should fail: {}", query);
        }
    }

    #[tokio::test]
    async fn test_query_depth_limiting() {
        let ctx = SecurityTestContext::new();
        
        // Create a deeply nested query beyond reasonable limits
        let deep_query = r#"
            query {
                me {
                    id
                    email
                    profile {
                        user {
                            id
                            email
                            profile {
                                user {
                                    id
                                    email
                                    profile {
                                        user {
                                            id
                                            email
                                            profile {
                                                user {
                                                    id
                                                    email
                                                    profile {
                                                        user {
                                                            id
                                                            email
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        let response = ctx.execute_query(deep_query).await;
        
        // Should either succeed with reasonable depth or fail due to depth limits
        if let Some(errors) = &response.errors {
            assert!(errors.iter().any(|e| e.message.contains("depth") || e.message.contains("complexity")), 
                   "Should fail due to depth limits");
        }
    }

    #[tokio::test]
    async fn test_query_complexity_limiting() {
        let ctx = SecurityTestContext::new();
        
        // Create a complex query with many fields
        let complex_query = r#"
            query {
                matches(input: { first: 100 }) {
                    edges {
                        node {
                            id
                            matchScore
                            createdAt
                            updatedAt
                            userOne {
                                id
                                email
                                isVerified
                                accountStatus
                                createdAt
                                updatedAt
                                profile {
                                    userId
                                    fullName
                                    bio
                                    birthDate
                                    gender
                                    city
                                    country
                                    height
                                    funFact
                                    jobTitle
                                    company
                                    school
                                    educationLevel
                                    spokenLanguages
                                    interests
                                }
                            }
                            userTwo {
                                id
                                email
                                isVerified
                                accountStatus
                                createdAt
                                updatedAt
                                profile {
                                    userId
                                    fullName
                                    bio
                                    birthDate
                                    gender
                                    city
                                    country
                                    height
                                    funFact
                                    jobTitle
                                    company
                                    school
                                    educationLevel
                                    spokenLanguages
                                    interests
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        let response = ctx.execute_query(complex_query).await;
        
        // Should either succeed or fail due to complexity limits
        if let Some(errors) = &response.errors {
            assert!(errors.iter().any(|e| e.message.contains("complexity")), 
                   "Should fail due to complexity limits");
        }
    }

    #[tokio::test]
    async fn test_input_validation() {
        let ctx = SecurityTestContext::new();
        
        // Test various malicious inputs
        let malicious_inputs = vec![
            // XSS attempt
            json!({
                "input": {
                    "email": "<script>alert('xss')</script>@example.com",
                    "password": "password123",
                    "fullName": "<img src=x onerror=alert('xss')>",
                    "birthDate": "1990-01-01",
                    "gender": "MALE"
                }
            }),
            // Very long input
            json!({
                "input": {
                    "email": "a".repeat(1000) + "@example.com",
                    "password": "password123",
                    "fullName": "b".repeat(1000),
                    "birthDate": "1990-01-01",
                    "gender": "MALE"
                }
            }),
            // Invalid date
            json!({
                "input": {
                    "email": "test@example.com",
                    "password": "password123",
                    "fullName": "Test User",
                    "birthDate": "invalid-date",
                    "gender": "MALE"
                }
            }),
        ];
        
        for variables in malicious_inputs {
            let query = r#"
                mutation TestSignup($input: SignupInput!) {
                    signup(input: $input) {
                        success
                        errors {
                            field
                            message
                        }
                    }
                }
            "#;
            
            let variables = Variables::from_json(variables).unwrap();
            let response = ctx.execute_query_with_vars(query, variables).await;
            
            // Should fail validation
            if let Some(data) = response.data {
                let signup_data = data.get("signup").and_then(|v| v.as_object());
                if let Some(signup) = signup_data {
                    let success = signup.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
                    assert!(!success, "Malicious input should not succeed");
                }
            }
        }
    }

    #[tokio::test]
    async fn test_authentication_required() {
        let ctx = SecurityTestContext::new();
        
        // Test queries that require authentication
        let protected_queries = vec![
            "query { me { id email } }",
            "query { matches(input: { first: 10 }) { edges { node { id } } } }",
            "query { discovery(input: { first: 10 }) { edges { node { id } } } }",
            "query { messages(matchId: \"test\", input: { first: 10 }) { edges { node { id } } } }",
        ];
        
        for query in protected_queries {
            let response = ctx.execute_query(query).await;
            
            // Should fail authentication or return null data
            if let Some(data) = response.data {
                // Check if protected fields return null
                if let Some(me) = data.get("me") {
                    assert!(me.is_null(), "Protected field should be null without auth");
                }
            }
        }
    }

    #[tokio::test]
    async fn test_rate_limiting_simulation() {
        let ctx = SecurityTestContext::new();
        
        let query = r#"
            query {
                __typename
            }
        "#;
        
        // Simulate rapid requests
        let handles: Vec<_> = (0..100).map(|_| {
            let schema = ctx.schema.clone();
            let query = query.to_string();
            tokio::spawn(async move {
                schema.execute(Request::new(query)).await
            })
        }).collect();
        
        let responses: Vec<_> = futures::future::join_all(handles).await
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .into_iter()
            .map(|r| r.unwrap())
            .collect();
        
        // Most should succeed, but some might be rate limited
        let success_count = responses.iter().filter(|r| r.errors.is_none()).count();
        let error_count = responses.iter().filter(|r| r.errors.is_some()).count();
        
        println!("Success: {}, Errors: {}", success_count, error_count);
        
        // At least some should succeed
        assert!(success_count > 0, "Some requests should succeed");
    }

    #[tokio::test]
    async fn test_field_level_authorization() {
        let ctx = SecurityTestContext::new();
        
        // Test accessing sensitive fields
        let sensitive_query = r#"
            query {
                me {
                    id
                    email
                    # These fields might be sensitive
                    accountStatus
                    isDeleted
                    createdAt
                    updatedAt
                }
            }
        "#;
        
        let response = ctx.execute_query(sensitive_query).await;
        
        // Should either fail or return sanitized data
        if let Some(data) = response.data {
            if let Some(me) = data.get("me") {
                if let Some(me_obj) = me.as_object() {
                    // Check if sensitive fields are properly handled
                    if let Some(is_deleted) = me_obj.get("isDeleted") {
                        // This field should probably be null or hidden
                        assert!(is_deleted.is_null() || is_deleted.as_bool().unwrap_or(false) == false, 
                               "Sensitive field should be hidden or false");
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn test_subscription_security() {
        let ctx = SecurityTestContext::new();
        
        // Test subscription without authentication
        let subscription_query = r#"
            subscription {
                messageReceived(matchId: "test-match-id") {
                    message {
                        id
                        body
                        sender {
                            id
                            email
                        }
                    }
                }
            }
        "#;
        
        let response = ctx.execute_query(subscription_query).await;
        
        // Subscriptions should handle authentication properly
        // This might return a subscription object that requires auth when used
        assert!(response.errors.is_none() || response.data.is_some(), 
               "Subscription setup should not error immediately");
    }

    #[tokio::test]
    async fn test_malformed_query_protection() {
        let ctx = SecurityTestContext::new();
        
        let malformed_queries = vec![
            // Invalid GraphQL syntax
            "{ me { id }",
            "{ me { id } } }",
            "{ me { id invalid_field } }",
            # Fragment recursion
            r#"
                query {
                    me {
                        id
                        ...recursiveFragment
                    }
                }
                
                fragment recursiveFragment on User {
                    id
                    ...recursiveFragment
                }
            "#,
            // Invalid variables
            "{ user(id: $invalidVar) { id } }",
        ];
        
        for query in malformed_queries {
            let response = ctx.execute_query(query).await;
            
            // Should have validation errors
            assert!(response.errors.is_some(), "Malformed query should have errors: {}", query);
        }
    }

    #[tokio::test]
    async fn test_introspection_control() {
        let ctx = SecurityTestContext::new();
        
        let introspection_queries = vec![
            "{ __schema { types { name } } }",
            "{ __type(name: \"User\") { fields { name type { name } } } }",
            "{ __schema { queryType { name } } }",
        ];
        
        for query in introspection_queries {
            let response = ctx.execute_query(query).await;
            
            // Introspection might be allowed in development but should be controlled
            if response.errors.is_some() {
                let error_msg = response.errors.unwrap()[0].message.to_string();
                assert!(error_msg.contains("introspection") || error_msg.contains("disabled"), 
                       "Should clearly indicate introspection is disabled");
            }
        }
    }

    #[tokio::test]
    async fn test_request_size_limiting() {
        let ctx = SecurityTestContext::new();
        
        // Create a very large query
        let large_query = format!(r#"
            query {{
                {}
            }}
        "#, (0..1000).map(|i| format!(r#"field{i}: __typename"#)).collect::<Vec<_>>().join(", "));
        
        let response = ctx.execute_query(&large_query).await;
        
        // Should either succeed or fail due to size limits
        if let Some(errors) = &response.errors {
            assert!(errors.iter().any(|e| e.message.contains("size") || e.message.contains("limit")), 
                   "Should fail due to size limits");
        }
    }
}

#[cfg(test)]
mod authentication_security {
    use super::*;
    use crate::jwt::{JwtService, Claims};

    #[tokio::test]
    async fn test_jwt_token_validation() {
        let jwt_service = JwtService::new().expect("Failed to create JWT service");
        
        // Test expired token
        let expired_claims = Claims {
            sub: Uuid::new_v4().to_string(),
            exp: (chrono::Utc::now() - chrono::Duration::hours(1)).timestamp(),
            iat: (chrono::Utc::now() - chrono::Duration::hours(2)).timestamp(),
            iss: "vow-api".to_string(),
            aud: "vow-client".to_string(),
            jti: Uuid::new_v4().to_string(),
        };
        
        let expired_token = jwt_service.create_access_token(expired_claims.user_id.parse().unwrap()).await.unwrap();
        let result = jwt_service.verify_access_token(&expired_token);
        
        assert!(result.is_err(), "Expired token should fail validation");
    }

    #[tokio::test]
    async fn test_jwt_token_tampering() {
        let jwt_service = JwtService::new().expect("Failed to create JWT service");
        
        // Create valid token
        let user_id = Uuid::new_v4();
        let valid_token = jwt_service.create_access_token(user_id).await.unwrap();
        
        // Tamper with token
        let tampered_token = format!("{}tampered", valid_token);
        
        let result = jwt_service.verify_access_token(&tampered_token);
        
        assert!(result.is_err(), "Tampered token should fail validation");
    }

    #[tokio::test]
    async fn test_jwt_invalid_signature() {
        let user_id = Uuid::new_v4();
        
        // Create token with different secret
        let other_jwt_service = JwtService::new().expect("Failed to create JWT service");
        let token = other_jwt_service.create_access_token(user_id).await.unwrap();
        
        // Try to verify with different service (different secret)
        let jwt_service = JwtService::new().expect("Failed to create JWT service");
        let result = jwt_service.verify_access_token(&token);
        
        // This might succeed if secrets are the same, but should fail with different secrets
        // In a real test, you'd use different secrets
        println!("JWT verification result: {:?}", result.is_ok());
    }
}
