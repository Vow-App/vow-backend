#[cfg(test)]
use async_graphql::{Schema, Request, Variables};
use std::time::{Duration, Instant};
use std::sync::Arc;
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::graphql::schema::{create_schema_with_context, AppSchema};
use crate::graphql::context::GraphQLContext;

#[cfg(test)]
mod load_tests {
    use super::*;

    struct LoadTestContext {
        schema: Arc<AppSchema>,
    }

    impl LoadTestContext {
        async fn new() -> Self {
            let pool = create_test_pool().await;
            let context = GraphQLContext::new(pool);
            let schema = create_schema_with_context(context)
                .expect("Failed to create test schema");
            
            Self { schema: Arc::new(schema) }
        }

        async fn execute_concurrent_requests(
            &self,
            query: &str,
            concurrent_requests: usize,
        ) -> Vec<(async_graphql::Response, Duration)> {
            let semaphore = Arc::new(Semaphore::new(concurrent_requests));
            let mut handles = Vec::new();
            
            for i in 0..concurrent_requests {
                let permit = semaphore.clone().acquire_owned().await.unwrap();
                let schema = self.schema.clone();
                let query = query.to_string();
                
                let handle = tokio::spawn(async move {
                    let _permit = permit; // Hold permit for the duration
                    let start = Instant::now();
                    let response = schema.execute(Request::new(query)).await;
                    let duration = start.elapsed();
                    (response, duration, i)
                });
                
                handles.push(handle);
            }
            
            let results: Vec<_> = futures::future::join_all(handles).await
                .into_iter()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
                .into_iter()
                .map(|(response, duration, _)| (response, duration))
                .collect();
            
            results
        }
    }

    async fn create_test_pool() -> sqlx::PgPool {
        sqlx::PgPool::connect("postgresql://test:test@localhost/test_db")
            .await
            .expect("Failed to create test pool")
    }

    #[tokio::test]
    async fn test_concurrent_simple_queries() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query {
                __typename
            }
        "#;
        
        let concurrent_requests = 50;
        let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
        
        // Analyze results
        let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
        let error_count = results.iter().filter(|(r, _)| r.errors.is_some()).count();
        let durations: Vec<Duration> = results.iter().map(|(_, d)| *d).collect();
        
        let avg_duration = durations.iter().sum::<Duration>() / durations.len() as u32;
        let max_duration = durations.iter().max().unwrap();
        let min_duration = durations.iter().min().unwrap();
        
        println!("Concurrent simple queries:");
        println!("  Success: {}, Errors: {}", success_count, error_count);
        println!("  Avg duration: {:?}", avg_duration);
        println!("  Max duration: {:?}", max_duration);
        println!("  Min duration: {:?}", min_duration);
        
        // Assertions
        assert_eq!(success_count, concurrent_requests, "All requests should succeed");
        assert!(avg_duration < Duration::from_millis(100), "Average should be fast");
        assert!(max_duration < Duration::from_millis(500), "Max should be reasonable");
    }

    #[tokio::test]
    async fn test_concurrent_complex_queries() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query {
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
                                }
                            }
                            userTwo {
                                id
                                fullName
                                profile {
                                    bio
                                    city
                                }
                            }
                        }
                    }
                }
            }
        "#;
        
        let concurrent_requests = 20;
        let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
        
        // Analyze results
        let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
        let error_count = results.iter().filter(|(r, _)| r.errors.is_some()).count();
        let durations: Vec<Duration> = results.iter().map(|(_, d)| *d).collect();
        
        let avg_duration = durations.iter().sum::<Duration>() / durations.len() as u32;
        let max_duration = durations.iter().max().unwrap();
        
        println!("Concurrent complex queries:");
        println!("  Success: {}, Errors: {}", success_count, error_count);
        println!("  Avg duration: {:?}", avg_duration);
        println!("  Max duration: {:?}", max_duration);
        
        // Assertions
        assert!(success_count >= concurrent_requests * 8 / 10, "At least 80% should succeed");
        assert!(avg_duration < Duration::from_millis(1000), "Average should be reasonable");
    }

    #[tokio::test]
    async fn test_concurrent_mutations() {
        let ctx = LoadTestContext::new().await;
        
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
        
        let concurrent_requests = 30;
        let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
        
        // Analyze results
        let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
        let error_count = results.iter().filter(|(r, _)| r.errors.is_some()).count();
        let durations: Vec<Duration> = results.iter().map(|(_, d)| *d).collect();
        
        let avg_duration = durations.iter().sum::<Duration>() / durations.len() as u32;
        
        println!("Concurrent mutations:");
        println!("  Success: {}, Errors: {}", success_count, error_count);
        println!("  Avg duration: {:?}", avg_duration);
        
        // Mutations might have conflicts due to unique constraints
        assert!(success_count + error_count == concurrent_requests, "All requests should complete");
        assert!(avg_duration < Duration::from_millis(500), "Average should be fast");
    }

    #[tokio::test]
    async fn test_ramp_up_load() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query {
                me {
                    id
                    email
                }
            }
        "#;
        
        let max_concurrent = 100;
        let ramp_up_steps = 10;
        let step_duration = Duration::from_millis(100);
        
        for step in 1..=ramp_up_steps {
            let concurrent = (max_concurrent / ramp_up_steps) * step;
            println!("Ramp up step {}: {} concurrent requests", step, concurrent);
            
            let start = Instant::now();
            let results = ctx.execute_concurrent_requests(query, concurrent).await;
            let step_duration = start.elapsed();
            
            let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
            let avg_duration = results.iter().map(|(_, d)| *d).sum::<Duration>() / results.len() as u32;
            
            println!("  Step {}: Success {}, Avg {:?}, Total {:?}", 
                    step, success_count, avg_duration, step_duration);
            
            // Performance should degrade gracefully
            if step > 1 {
                assert!(success_count >= concurrent * 7 / 10, "At least 70% should succeed under load");
            }
            
            // Wait before next step
            tokio::time::sleep(step_duration).await;
        }
    }

    #[tokio::test]
    async fn test_sustained_load() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query {
                discovery(input: { first: 10 }) {
                    edges {
                        node {
                            id
                            fullName
                            bio
                        }
                    }
                }
            }
        "#;
        
        let concurrent_requests = 20;
        let duration = Duration::from_secs(5);
        let start_time = Instant::now();
        
        let mut total_requests = 0;
        let mut successful_requests = 0;
        
        while start_time.elapsed() < duration {
            let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
            
            total_requests += results.len();
            successful_requests += results.iter().filter(|(r, _)| r.errors.is_none()).count();
            
            // Small delay between batches
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        
        let success_rate = successful_requests as f64 / total_requests as f64;
        let requests_per_second = total_requests as f64 / duration.as_secs_f64();
        
        println!("Sustained load test:");
        println!("  Total requests: {}", total_requests);
        println!("  Successful: {} ({:.2}%)", successful_requests, success_rate * 100.0);
        println!("  Requests/sec: {:.2}", requests_per_second);
        
        // Assertions
        assert!(success_rate >= 0.8, "Success rate should be at least 80%");
        assert!(requests_per_second >= 10.0, "Should handle at least 10 req/sec");
    }

    #[tokio::test]
    async fn test_memory_stability_under_load() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query MemoryTest {
                matches(input: { first: 50 }) {
                    edges {
                        node {
                            id
                            matchScore
                            createdAt
                            userOne {
                                id
                                fullName
                                email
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
                                email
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
        
        let iterations = 10;
        let concurrent_requests = 10;
        
        for i in 0..iterations {
            println!("Memory stability iteration {}", i + 1);
            
            let start = Instant::now();
            let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
            let iteration_time = start.elapsed();
            
            let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
            
            println!("  Iteration {}: Success {}, Duration {:?}", i + 1, success_count, iteration_time);
            
            // Performance should remain stable
            assert!(success_count >= concurrent_requests * 8 / 10, "Success rate should remain high");
            assert!(iteration_time < Duration::from_millis(2000), "Iteration should complete quickly");
        }
    }

    #[tokio::test]
    async fn test_mixed_workload() {
        let ctx = LoadTestContext::new().await;
        
        let queries = vec![
            // Simple query
            ("simple", r#"{ __typename }"#),
            // Complex query
            ("complex", r#"
                {
                    matches(input: { first: 10 }) {
                        edges {
                            node {
                                id
                                matchScore
                                userOne { id fullName }
                                userTwo { id fullName }
                            }
                        }
                    }
                }
            "#),
            // Mutation
            ("mutation", r#"
                mutation {
                    signup(input: {
                        email: "test@example.com"
                        password: "password123"
                        fullName: "Test User"
                        birthDate: "1990-01-01"
                        gender: MALE
                    }) {
                        success
                    }
                }
            "#),
        ];
        
        let total_requests = 60;
        let requests_per_type = total_requests / queries.len();
        
        let mut handles = Vec::new();
        
        for (query_type, query) in queries {
            for _ in 0..requests_per_type {
                let schema = ctx.schema.clone();
                let query = query.to_string();
                let query_type = query_type.to_string();
                
                let handle = tokio::spawn(async move {
                    let start = Instant::now();
                    let response = schema.execute(Request::new(query)).await;
                    let duration = start.elapsed();
                    (query_type, response, duration)
                });
                
                handles.push(handle);
            }
        }
        
        let results: Vec<_> = futures::future::join_all(handles).await
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
            .unwrap()
            .into_iter()
            .map(|(query_type, response, duration)| (query_type, response, duration))
            .collect();
        
        // Analyze results by query type
        let mut stats: std::collections::HashMap<String, (usize, Duration)> = std::collections::HashMap::new();
        
        for (query_type, response, duration) in results {
            let entry = stats.entry(query_type).or_insert((0, Duration::ZERO));
            if response.errors.is_none() {
                entry.0 += 1;
            }
            entry.1 += duration;
        }
        
        println!("Mixed workload results:");
        for (query_type, (success_count, total_duration)) in stats {
            let avg_duration = total_duration / requests_per_type as u32;
            let success_rate = success_count as f64 / requests_per_type as f64;
            println!("  {}: {}/{} ({:.1}%) success, avg duration: {:?}", 
                    query_type, success_count, requests_per_type, success_rate * 100.0, avg_duration);
        }
        
        // Overall assertions
        let total_success = results.iter().filter(|(_, r, _)| r.errors.is_none()).count();
        assert!(total_success >= total_requests * 8 / 10, "At least 80% should succeed overall");
    }
}

#[cfg(test)]
mod stress_tests {
    use super::*;

    #[tokio::test]
    async fn test_maximum_concurrent_requests() {
        let ctx = LoadTestContext::new().await;
        
        let query = r#"
            query {
                __typename
            }
        "#;
        
        let concurrent_requests = 200; // High concurrency
        let results = ctx.execute_concurrent_requests(query, concurrent_requests).await;
        
        let success_count = results.iter().filter(|(r, _)| r.errors.is_none()).count();
        let error_count = results.iter().filter(|(r, _)| r.errors.is_some()).count();
        
        println!("Maximum concurrency test:");
        println!("  Concurrent requests: {}", concurrent_requests);
        println!("  Success: {}, Errors: {}", success_count, error_count);
        
        // System should handle high concurrency gracefully
        assert!(success_count >= concurrent_requests / 2, "At least 50% should succeed under extreme load");
    }

    #[tokio::test]
    async fn test_large_query_response() {
        let ctx = LoadTestContext::new().await;
        
        // Query that returns a lot of data
        let query = r#"
            query LargeResponse {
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
        
        let start = Instant::now();
        let response = ctx.schema.execute(Request::new(query)).await;
        let duration = start.elapsed();
        
        println!("Large query response:");
        println!("  Duration: {:?}", duration);
        println!("  Has errors: {}", response.errors.is_some());
        
        // Should handle large responses
        assert!(duration < Duration::from_millis(2000), "Large response should be handled quickly");
    }
}
