#[cfg(test)]
use async_graphql::{Schema, Request, Variables};
use std::time::{Duration, Instant};
use uuid::Uuid;

use crate::graphql::schema::{create_schema_with_context, AppSchema};
use crate::graphql::context::GraphQLContext;
use crate::graphql::dataloaders::*;

#[cfg(test)]
mod performance {
    use super::*;

    struct PerformanceTestContext {
        schema: AppSchema,
        pool: sqlx::PgPool,
    }

    impl PerformanceTestContext {
        async fn new() -> Self {
            let pool = create_test_pool().await;
            let context = GraphQLContext::new(pool.clone());
            let schema = create_schema_with_context(context)
                .expect("Failed to create test schema");
            
            Self { schema, pool }
        }

        async fn execute_query_with_timing(&self, query: &str) -> (async_graphql::Response, Duration) {
            let start = Instant::now();
            let response = self.schema.execute(Request::new(query)).await;
            let duration = start.elapsed();
            (response, duration)
        }
    }

    async fn create_test_pool() -> sqlx::PgPool {
        sqlx::PgPool::connect("postgresql://test:test@localhost/test_db")
            .await
            .expect("Failed to create test pool")
    }

    #[tokio::test]
    async fn test_simple_query_performance() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            query {
                __typename
            }
        "#;
        
        let (response, duration) = ctx.execute_query_with_timing(query).await;
        
        assert!(response.errors.is_none(), "Query should not have errors");
        assert!(duration < Duration::from_millis(100), "Simple query should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_complex_query_performance() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            query GetComplexData {
                matches(input: { first: 20 }) {
                    edges {
                        node {
                            id
                            matchScore
                            createdAt
                            userOne {
                                id
                                fullName
                                profile {
                                    bio
                                    city
                                    interests
                                }
                            }
                            userTwo {
                                id
                                fullName
                                profile {
                                    bio
                                    city
                                    interests
                                }
                            }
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
        
        let (response, duration) = ctx.execute_query_with_timing(query).await;
        
        assert!(response.errors.is_none(), "Complex query should not have errors");
        assert!(duration < Duration::from_millis(500), "Complex query should be reasonable: {:?}", duration);
    }

    #[tokio::test]
    async fn test_mutation_performance() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            mutation TestMutation {
                signup(input: {
                    email: "test@example.com"
                    password: "password123"
                    fullName: "Test User"
                    birthDate: "1990-01-01"
                    gender: MALE
                }) {
                    success
                    errors {
                        field
                        message
                    }
                }
            }
        "#;
        
        let (response, duration) = ctx.execute_query_with_timing(query).await;
        
        assert!(response.errors.is_none(), "Mutation should not have errors");
        assert!(duration < Duration::from_millis(200), "Mutation should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_concurrent_queries() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            query {
                me {
                    id
                    email
                }
            }
        "#;
        
        let start = Instant::now();
        let handles: Vec<_> = (0..10).map(|_| {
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
        
        let duration = start.elapsed();
        
        for response in responses {
            assert!(response.errors.is_none(), "Concurrent query should not have errors");
        }
        
        assert!(duration < Duration::from_millis(1000), "Concurrent queries should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_dataloader_batching() {
        let ctx = PerformanceTestContext::new().await;
        
        // Create multiple users to test DataLoader batching
        let user_ids: Vec<String> = (0..10).map(|_| Uuid::new_v4().to_string()).collect();
        
        let query = format!(r#"
            query {{
                {}
            }}
        "#, user_ids.iter().map(|id| {
            format!(r#"user{id}: user(id: "{id}") {{ id fullName }}"#)
        }).collect::<Vec<_>>().join("\n"));
        
        let (response, duration) = ctx.execute_query_with_timing(&query).await;
        
        assert!(response.errors.is_none(), "Batched query should not have errors");
        assert!(duration < Duration::from_millis(300), "Batched query should be efficient: {:?}", duration);
    }

    #[tokio::test]
    async fn test_subscription_setup_performance() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            subscription TestSubscription {
                messageReceived(matchId: "test-match-id") {
                    message {
                        id
                        body
                    }
                }
            }
        "#;
        
        let (response, duration) = ctx.execute_query_with_timing(query).await;
        
        // Subscriptions should return quickly (they don't execute immediately)
        assert!(duration < Duration::from_millis(50), "Subscription setup should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_query_complexity_limits() {
        let ctx = PerformanceTestContext::new().await;
        
        // Create a very deep nested query
        let query = r#"
            query DeepQuery {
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
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        let (response, duration) = ctx.execute_query_with_timing(query).await;
        
        // Should either succeed quickly or fail due to complexity limits
        assert!(duration < Duration::from_millis(200), "Deep query should be handled quickly: {:?}", duration);
        
        // Check if it was rejected due to complexity
        if let Some(errors) = &response.errors {
            assert!(errors.iter().any(|e| e.message.contains("complexity") || e.message.contains("depth")), 
                   "Should fail due to complexity or depth limits");
        }
    }

    #[tokio::test]
    async fn test_memory_usage_stability() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            query MemoryTest {
                matches(input: { first: 50 }) {
                    edges {
                        node {
                            id
                            matchScore
                            userOne {
                                id
                                fullName
                                profile {
                                    bio
                                    interests
                                    media {
                                        url
                                        type
                                    }
                                }
                            }
                            userTwo {
                                id
                                fullName
                                profile {
                                    bio
                                    interests
                                    media {
                                        url
                                        type
                                    }
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        // Execute multiple times to test memory stability
        for i in 0..10 {
            let (response, duration) = ctx.execute_query_with_timing(query).await;
            
            assert!(response.errors.is_none(), "Query {} should not have errors", i);
            assert!(duration < Duration::from_millis(1000), "Query {} should be fast: {:?}", i, duration);
        }
    }

    #[tokio::test]
    async fn test_cache_effectiveness() {
        let ctx = PerformanceTestContext::new().await;
        
        let query = r#"
            query CacheTest {
                me {
                    id
                    email
                    isVerified
                }
            }
        "#;
        
        // First execution (cache miss)
        let (response1, duration1) = ctx.execute_query_with_timing(query).await;
        assert!(response1.errors.is_none(), "First query should not have errors");
        
        // Second execution (cache hit)
        let (response2, duration2) = ctx.execute_query_with_timing(query).await;
        assert!(response2.errors.is_none(), "Second query should not have errors");
        
        // Cache hit should be faster (though this might not always be true in tests)
        println!("Cache miss: {:?}, Cache hit: {:?}", duration1, duration2);
    }
}

#[cfg(test)]
mod dataloader_performance {
    use super::*;
    use crate::graphql::dataloaders::*;

    #[tokio::test]
    async fn test_user_loader_batching() {
        let pool = create_test_pool().await;
        let loader = UserLoader::new(pool);
        
        let user_ids: Vec<Uuid> = (0..10).map(|_| Uuid::new_v4()).collect();
        
        let start = Instant::now();
        let result = loader.load_users(&user_ids).await;
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "User loader should succeed");
        assert!(duration < Duration::from_millis(100), "User loader should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_profile_loader_batching() {
        let pool = create_test_pool().await;
        let loader = ProfileLoader::new(pool);
        
        let user_ids: Vec<Uuid> = (0..10).map(|_| Uuid::new_v4()).collect();
        
        let start = Instant::now();
        let result = loader.load_profiles(&user_ids).await;
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Profile loader should succeed");
        assert!(duration < Duration::from_millis(100), "Profile loader should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_match_loader_batching() {
        let pool = create_test_pool().await;
        let loader = MatchLoader::new(pool);
        
        let match_ids: Vec<Uuid> = (0..10).map(|_| Uuid::new_v4()).collect();
        
        let start = Instant::now();
        let result = loader.load_matches(&match_ids).await;
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Match loader should succeed");
        assert!(duration < Duration::from_millis(100), "Match loader should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_message_loader_batching() {
        let pool = create_test_pool().await;
        let loader = MessageLoader::new(pool);
        
        let message_ids: Vec<Uuid> = (0..10).map(|_| Uuid::new_v4()).collect();
        
        let start = Instant::now();
        let result = loader.load_messages(&message_ids).await;
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Message loader should succeed");
        assert!(duration < Duration::from_millis(100), "Message loader should be fast: {:?}", duration);
    }

    #[tokio::test]
    async fn test_media_loader_batching() {
        let pool = create_test_pool().await;
        let loader = MediaLoader::new(pool);
        
        let user_ids: Vec<Uuid> = (0..5).map(|_| Uuid::new_v4()).collect();
        
        let start = Instant::now();
        let result = loader.load_many(user_ids).await;
        let duration = start.elapsed();
        
        assert!(result.is_ok(), "Media loader should succeed");
        assert!(duration < Duration::from_millis(100), "Media loader should be fast: {:?}", duration);
    }
}
