#[cfg(test)]
use async_graphql::{Schema, Request, Variables};
use uuid::Uuid;
use chrono::Utc;

use crate::graphql::schema::{create_schema_with_context, AppSchema};
use crate::graphql::context::GraphQLContext;
use crate::graphql::types::common::*;
use crate::errors::AppError;

// Test utilities
struct TestContext {
    schema: AppSchema,
}

impl TestContext {
    fn new() -> Self {
        let pool = create_test_pool();
        let context = GraphQLContext::new(pool);
        let schema = create_schema_with_context(context)
            .expect("Failed to create test schema");
        
        Self { schema }
    }

    async fn execute_query(&self, query: &str) -> async_graphql::Response {
        let request = Request::new(query)
            .variables(Variables::default());
        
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
    // In real tests, you'd use a test database
    // For now, this is a placeholder
    sqlx::PgPool::connect("postgresql://test:test@localhost/test_db")
        .await
        .expect("Failed to create test pool")
}

#[tokio::test]
async fn test_user_query() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        query GetUser {
            me {
                id
                email
                isVerified
                accountStatus
                createdAt
            }
        }
    "#;
    
    let response = test_ctx.execute_query(query).await;
    
    // In a real test, you'd mock authentication
    // For now, we'll test the structure
    assert!(response.errors.is_none(), "Query should not have errors: {:?}", response.errors);
}

#[tokio::test]
async fn test_signup_mutation() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        mutation Signup($input: SignupInput!) {
            signup(input: $input) {
                success
                data {
                    accessToken
                    refreshToken
                    user {
                        id
                        email
                        isVerified
                    }
                }
                errors {
                    field
                    message
                }
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "email": "test@example.com",
            "password": "password123",
            "fullName": "Test User",
            "birthDate": "1990-01-01",
            "gender": "MALE"
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test successful signup structure
    assert!(response.errors.is_none(), "Signup should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let signup_data = data.get("signup")
            .and_then(|v| v.as_object());
        
        assert!(signup_data.is_some(), "Should return signup data");
        assert!(
            signup_data.unwrap().get("success").and_then(|v| v.as_bool()).unwrap_or(false),
            "Signup should be successful"
        );
    }
}

#[tokio::test]
async fn test_login_mutation() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        mutation Login($input: LoginInput!) {
            login(input: $input) {
                success
                data {
                    accessToken
                    refreshToken
                    user {
                        id
                        email
                        isVerified
                    }
                }
                errors {
                    field
                    message
                }
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "login": "test@example.com",
            "password": "password123"
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test login structure
    assert!(response.errors.is_none(), "Login should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let login_data = data.get("login")
            .and_then(|v| v.as_object());
        
        assert!(login_data.is_some(), "Should return login data");
    }
}

#[tokio::test]
async fn test_swipe_mutation() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        mutation Swipe($input: SwipeInput!) {
            swipe(input: $input) {
                success
                data {
                    match {
                        id
                        matchScore
                        createdAt
                    }
                    isNewMatch
                }
                errors {
                    field
                    message
                }
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "targetId": "550e8400-e29b-41d4-a716-446655440000",
            "actionType": "LIKE",
            "origin": "SWIPE_DECK"
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test swipe structure
    assert!(response.errors.is_none(), "Swipe should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let swipe_data = data.get("swipe")
            .and_then(|v| v.as_object());
        
        assert!(swipe_data.is_some(), "Should return swipe data");
        assert!(
            swipe_data.unwrap().get("success").and_then(|v| v.as_bool()).unwrap_or(false),
            "Swipe should be successful"
        );
    }
}

#[tokio::test]
async fn test_matches_query() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        query GetMatches($input: GetMatchesInput!) {
            matches(input: $input) {
                edges {
                    node {
                        id
                        matchScore
                        createdAt
                        userOne {
                            id
                            email
                        }
                        userTwo {
                            id
                            email
                        }
                    }
                    cursor
                }
                pageInfo {
                    hasNextPage
                    hasPreviousPage
                    startCursor
                    endCursor
                }
                totalCount
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "first": 10
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test matches query structure
    assert!(response.errors.is_none(), "Matches query should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let matches_data = data.get("matches")
            .and_then(|v| v.as_object());
        
        assert!(matches_data.is_some(), "Should return matches data");
        
        let edges = matches_data.unwrap().get("edges")
            .and_then(|v| v.as_array());
        assert!(edges.is_some(), "Should return edges");
    }
}

#[tokio::test]
async fn test_discovery_query() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        query Discovery($input: DiscoveryInput!) {
            discovery(input: $input) {
                edges {
                    node {
                        id
                        fullName
                        bio
                        birthDate
                        gender
                        city
                        country
                    }
                    cursor
                }
                pageInfo {
                    hasNextPage
                    hasPreviousPage
                }
                totalCount
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "first": 20,
            "maxDistance": 50,
            "minAge": 18,
            "maxAge": 30
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test discovery query structure
    assert!(response.errors.is_none(), "Discovery query should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let discovery_data = data.get("discovery")
            .and_then(|v| v.as_object());
        
        assert!(discovery_data.is_some(), "Should return discovery data");
    }
}

#[tokio::test]
async fn test_messaging_query() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        query GetMessages($matchId: ID!, $input: GetMessagesInput!) {
            messages(matchId: $matchId, input: $input) {
                edges {
                    node {
                        id
                        body
                        contentType
                        sender {
                            id
                            fullName
                        }
                        sentAt
                        deliveredAt
                        readAt
                    }
                    cursor
                }
                pageInfo {
                    hasNextPage
                    hasPreviousPage
                }
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "matchId": "550e8400-e29b-41d4-a716-446655440000",
        "input": {
            "first": 50
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test messaging query structure
    assert!(response.errors.is_none(), "Messages query should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let messages_data = data.get("messages")
            .and_then(|v| v.as_object());
        
        assert!(messages_data.is_some(), "Should return messages data");
    }
}

#[tokio::test]
async fn test_subscription_structure() {
    let test_ctx = TestContext::new();
    
    let query = r#"
        subscription MessageReceived($matchId: ID!) {
            messageReceived(matchId: $matchId) {
                message {
                    id
                    body
                    sender {
                        id
                        fullName
                    }
                    sentAt
                }
                matchId
                senderId
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "matchId": "550e8400-e29b-41d4-a716-446655440000"
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(query, variables).await;
    
    // Test subscription structure
    assert!(response.errors.is_none(), "Subscription should not have errors: {:?}", response.errors);
    
    if let Some(data) = response.data {
        let subscription_data = data.get("messageReceived")
            .and_then(|v| v.as_object());
        
        assert!(subscription_data.is_some(), "Should return subscription data");
    }
}

#[tokio::test]
async fn test_error_handling() {
    let test_ctx = TestContext::new();
    
    // Test invalid query
    let invalid_query = r#"
        query InvalidQuery {
            nonExistentField
        }
    "#;
    
    let response = test_ctx.execute_query(invalid_query).await;
    
    // Should have validation errors
    assert!(response.errors.is_some(), "Invalid query should have errors");
    
    // Test invalid input
    let invalid_mutation = r#"
        mutation InvalidSignup($input: SignupInput!) {
            signup(input: $input) {
                success
                errors {
                    field
                    message
                }
            }
        }
    "#;
    
    let variables = async_graphql::Variables::from_json(serde_json::json!({
        "input": {
            "email": "invalid-email",
            "password": "123" // Too short
        }
    })).unwrap();
    
    let response = test_ctx.execute_query_with_vars(invalid_mutation, variables).await;
    
    // Should have validation errors
    assert!(response.errors.is_some(), "Invalid input should have errors");
}
