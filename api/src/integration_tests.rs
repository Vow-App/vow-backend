//! Integration tests: run when DATABASE_URL is set (e.g. in CI). Cover repos, services, schema execution.

use crate::domain::{ActionType, Origin};
use crate::graphql::context::{GraphQLContext, Services};
use crate::graphql::dataloaders::{
    MatchLoader, MediaLoader, MessageLoader, ProfileLoader, SubscriptionLoader, UserLoader,
};
use crate::graphql::router;
use crate::graphql::schema;
use crate::repositories;
use crate::services::{
    ActionService, MatchService, MediaService, MessageService, ProfileService, SubscriptionService,
    SupportService, UserService,
};
use crate::test_helpers;
use async_graphql::dataloader::DataLoader;
use async_graphql::Request;
use uuid::Uuid;

/// Build a GraphQL request with the same context as production (ctx + all DataLoaders).
fn graphql_request(services: &Services, ctx: GraphQLContext, query: &str) -> Request {
    Request::new(query)
        .data(ctx)
        .data(DataLoader::new(
            UserLoader::new(services.user.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            ProfileLoader::new(services.profile.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MatchLoader::new(services.match_.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MessageLoader::new(services.message.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            MediaLoader::new(services.media.clone()),
            tokio::spawn,
        ))
        .data(DataLoader::new(
            SubscriptionLoader::new(services.subscription.clone()),
            tokio::spawn,
        ))
}

#[tokio::test]
async fn user_repo_get_by_id_missing() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::user_repo::get_user_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
}

#[tokio::test]
async fn user_repo_get_users_by_ids_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::user_repo::get_users_by_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    let r = repositories::user_repo::get_users_by_ids(&pool, &[Uuid::nil()])
        .await
        .unwrap();
    assert!(r.is_empty());
}

#[tokio::test]
async fn user_service_get_user_missing() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let svc = UserService::new(pool);
    let r = svc.get_user(Uuid::nil()).await.unwrap();
    assert!(r.is_none());
}

#[tokio::test]
async fn user_service_get_users_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let svc = UserService::new(pool);
    let r = svc.get_users(&[]).await.unwrap();
    assert!(r.is_empty());
}

#[tokio::test]
async fn schema_execute_introspection() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(&services, ctx, "{ __typename }");
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("__typename"));
    } else {
        panic!("expected Object root");
    }
}

#[tokio::test]
async fn schema_execute_user_query_none() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(
        &services,
        ctx,
        r#"{ user(id: "00000000-0000-0000-0000-000000000000") { id } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("user"));
    } else {
        panic!("expected Object root");
    }
}

#[tokio::test]
async fn profile_repo_get_missing_and_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::profile_repo::get_profile_by_user_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let r = repositories::profile_repo::get_profiles_by_user_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    assert!(
        repositories::profile_repo::get_app_settings(&pool, Uuid::nil())
            .await
            .unwrap()
            .is_none()
    );
    assert!(repositories::profile_repo::get_habits(&pool, Uuid::nil())
        .await
        .unwrap()
        .is_none());
    assert!(
        repositories::profile_repo::get_discovery_filters(&pool, Uuid::nil())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn profile_service_get_missing_and_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let svc = ProfileService::new(pool);
    assert!(svc.get_profile(Uuid::nil()).await.unwrap().is_none());
    assert!(svc.get_profiles(&[]).await.unwrap().is_empty());
    assert!(svc.get_profiles(&[Uuid::nil()]).await.unwrap().is_empty());
}

#[tokio::test]
async fn match_repo_get_missing_and_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::match_repo::get_match_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let r = repositories::match_repo::get_matches_by_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    let with_cursor =
        repositories::match_repo::get_matches_for_user(&pool, Uuid::nil(), 5, Some(Uuid::nil()))
            .await
            .unwrap();
    assert!(with_cursor.is_empty());
}

#[tokio::test]
async fn match_service_get_missing_empty_and_list() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let svc = MatchService::new(pool);
    assert!(svc.get_match(Uuid::nil()).await.unwrap().is_none());
    assert!(svc.get_matches(&[]).await.unwrap().is_empty());
    assert!(svc.get_matches(&[Uuid::nil()]).await.unwrap().is_empty());
    let list = svc
        .get_matches_for_user(Uuid::nil(), 10, None)
        .await
        .unwrap();
    assert!(list.is_empty());
    let list2 = svc
        .get_matches_for_user(Uuid::nil(), 5, Some(Uuid::nil()))
        .await
        .unwrap();
    assert!(list2.is_empty());
}

#[tokio::test]
async fn message_repo_and_service() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::message_repo::get_message_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let r = repositories::message_repo::get_messages_by_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    let with_cursor = repositories::message_repo::get_messages_for_match(
        &pool,
        Uuid::nil(),
        5,
        Some(Uuid::nil()),
    )
    .await
    .unwrap();
    assert!(with_cursor.is_empty());
    let reactions = repositories::message_repo::get_reactions_for_message(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(reactions.is_empty());
    let svc = MessageService::new(pool);
    assert!(svc.get_message(Uuid::nil()).await.unwrap().is_none());
    assert!(svc.get_messages(&[]).await.unwrap().is_empty());
    assert!(svc.get_messages(&[Uuid::nil()]).await.unwrap().is_empty());
    let msgs = svc
        .get_messages_for_match(Uuid::nil(), 5, Some(Uuid::nil()))
        .await
        .unwrap();
    assert!(msgs.is_empty());
}

#[tokio::test]
async fn media_repo_and_service() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::media_repo::get_media_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let r = repositories::media_repo::get_media_by_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    let r = repositories::media_repo::get_media_for_user(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_empty());
    let svc = MediaService::new(pool);
    assert!(svc.get_media(Uuid::nil()).await.unwrap().is_none());
    assert!(svc
        .get_media_for_user(Uuid::nil())
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn subscription_repo_and_service() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::subscription_repo::get_subscription_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let r = repositories::subscription_repo::get_subscriptions_by_ids(&pool, &[])
        .await
        .unwrap();
    assert!(r.is_empty());
    let _ = repositories::subscription_repo::get_subscriptions_by_ids(&pool, &[Uuid::nil()])
        .await
        .unwrap();
    assert!(
        repositories::subscription_repo::get_active_by_user_id(&pool, Uuid::nil())
            .await
            .unwrap()
            .is_none()
    );
    let svc = SubscriptionService::new(pool);
    assert!(svc.get_subscription(Uuid::nil()).await.unwrap().is_none());
    assert!(svc
        .get_active_for_user(Uuid::nil())
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn action_repo_and_service() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let r = repositories::action_repo::get_action_by_id(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(r.is_none());
    let match_svc = MatchService::new(pool.clone());
    let svc = ActionService::new(pool, match_svc);
    assert!(svc.get_action(Uuid::nil()).await.unwrap().is_none());
}

#[tokio::test]
async fn mutual_like_creates_match_no_duplicate() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO vow.users (id, email, account_status, created_at, updated_at)
        VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now()),
               ($3, $4, 'activated'::vow.account_status_enum, now(), now())
        "#,
    )
    .bind(user_a)
    .bind(format!("mutual-a-{}@test.vow", user_a))
    .bind(user_b)
    .bind(format!("mutual-b-{}@test.vow", user_b))
    .execute(&pool)
    .await
    .expect("insert users");

    let match_svc = MatchService::new(pool.clone());
    let action_svc = ActionService::new(pool.clone(), match_svc.clone());

    // A likes B (no match yet)
    action_svc
        .create_action(user_a, user_b, ActionType::Like, Origin::SwipeDeck, None)
        .await
        .expect("create_action A→B");
    let matches_a = match_svc
        .get_matches_for_user(user_a, 10, None)
        .await
        .unwrap();
    assert!(
        matches_a.is_empty(),
        "A should have no match before B likes back"
    );

    // B likes A → mutual like → match created
    action_svc
        .create_action(user_b, user_a, ActionType::Like, Origin::SwipeDeck, None)
        .await
        .expect("create_action B→A");
    let matches_a = match_svc
        .get_matches_for_user(user_a, 10, None)
        .await
        .unwrap();
    let matches_b = match_svc
        .get_matches_for_user(user_b, 10, None)
        .await
        .unwrap();
    assert_eq!(matches_a.len(), 1, "A should have one match");
    assert_eq!(matches_b.len(), 1, "B should have one match");
    assert_eq!(
        matches_a[0].id, matches_b[0].id,
        "same match for both users"
    );

    // Idempotence: B likes A again → no duplicate match
    action_svc
        .create_action(user_b, user_a, ActionType::Like, Origin::SwipeDeck, None)
        .await
        .expect("create_action B→A again");
    let matches_a2 = match_svc
        .get_matches_for_user(user_a, 10, None)
        .await
        .unwrap();
    let matches_b2 = match_svc
        .get_matches_for_user(user_b, 10, None)
        .await
        .unwrap();
    assert_eq!(matches_a2.len(), 1, "still one match for A");
    assert_eq!(matches_b2.len(), 1, "still one match for B");
    assert_eq!(matches_a2[0].id, matches_a[0].id, "same match id");
}

#[tokio::test]
async fn support_repo_and_service() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let top_picks = repositories::support_repo::get_top_picks_for_user(&pool, Uuid::nil(), 10)
        .await
        .unwrap();
    assert!(top_picks.is_empty());
    let quota = repositories::support_repo::get_daily_quota(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(quota.is_none());
    let wallet = repositories::support_repo::get_user_wallet(&pool, Uuid::nil())
        .await
        .unwrap();
    assert!(wallet.is_none());
    let blocked = repositories::support_repo::is_blocked(&pool, Uuid::nil(), Uuid::nil())
        .await
        .unwrap();
    assert!(!blocked);
    let svc = SupportService::new(pool);
    let picks = svc.get_top_picks_for_user(Uuid::nil(), 10).await.unwrap();
    assert!(picks.is_empty());
}

#[tokio::test]
async fn schema_execute_profile_match_queries() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(
        &services,
        ctx.clone(),
        r#"{ profile(userId: "00000000-0000-0000-0000-000000000000") { userId } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty(), "profile errors: {:?}", res.errors);
    let req2 = graphql_request(
        &services,
        ctx,
        r#"{ match(id: "00000000-0000-0000-0000-000000000000") { id } }"#,
    );
    let res2 = schema.execute(req2).await;
    assert!(res2.errors.is_empty(), "match_ errors: {:?}", res2.errors);
}

#[tokio::test]
async fn schema_execute_me_returns_none_when_unauthenticated() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(&services, ctx, "{ me { id } }");
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("me"));
    }
}

#[tokio::test]
async fn schema_execute_matches_for_user_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(
        &services,
        ctx,
        r#"{ matchesForUser(userId: "00000000-0000-0000-0000-000000000000", first: 10) { edges { node { id } } pageInfo { hasNextPage } } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("matchesForUser"));
    }
}

#[tokio::test]
async fn schema_execute_messages_for_match_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(
        &services,
        ctx,
        r#"{ messagesForMatch(matchId: "00000000-0000-0000-0000-000000000000", first: 10) { edges { node { id } } pageInfo { hasNextPage } } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
}

#[tokio::test]
async fn schema_execute_media_and_message_queries() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = GraphQLContext {
        request_id: Uuid::new_v4().to_string(),
        trace_id: Uuid::new_v4().to_string(),
        current_user_id: None,
        services: services.clone(),
    };
    let req = graphql_request(
        &services,
        ctx.clone(),
        r#"{ media(id: "00000000-0000-0000-0000-000000000000") { id } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    let req2 = graphql_request(
        &services,
        ctx,
        r#"{ message(id: "00000000-0000-0000-0000-000000000000") { id } }"#,
    );
    let res2 = schema.execute(req2).await;
    assert!(res2.errors.is_empty());
}
