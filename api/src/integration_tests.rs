//! Integration tests: run when DATABASE_URL is set (e.g. in CI). Cover repos, services, schema execution.

use std::sync::{Arc, OnceLock};

use crate::domain::{ActionType, Origin};
use crate::error::AppError;
use crate::graphql::context::{GraphQLContext, Services};
use crate::graphql::dataloaders::{
    MatchLoader, MediaLoader, MessageLoader, ProfileLoader, SubscriptionLoader, UserLoader,
};
use crate::graphql::router;
use crate::graphql::schema;
use crate::quota::FREE_DAILY_LIKES_LIMIT;
use crate::realtime::WsHub;
use crate::repositories;
use crate::services::{
    ActionService, DiscoveryService, MatchService, MediaService, MessageService, ProfileService,
    SubscriptionService, SupportService, UserService,
};
use crate::test_helpers;
use async_graphql::dataloader::DataLoader;
use async_graphql::Request;
use uuid::Uuid;

fn graphql_ctx(services: &Services, current_user_id: Option<Uuid>) -> GraphQLContext {
    GraphQLContext::new(
        Uuid::new_v4().to_string(),
        Uuid::new_v4().to_string(),
        current_user_id,
        services.clone(),
        Arc::new(WsHub::new()),
    )
}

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
    let ctx = graphql_ctx(&services, None);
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
    let ctx = graphql_ctx(&services, None);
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

/// One request touching every Query root field we rely on in tests / clients, so removing
/// a field from `QueryRoot` fails CI with a clear GraphQL validation error instead of only
/// breaking an individual test later.
#[tokio::test]
async fn schema_execute_all_query_root_fields_resolve() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = graphql_ctx(&services, None);
    let nil = "00000000-0000-0000-0000-000000000000";
    let query = format!(
        r#"{{
          user(id: "{nil}") {{ id }}
          me {{ id }}
          profile(userId: "{nil}") {{ userId }}
          match(id: "{nil}") {{ id }}
          media(id: "{nil}") {{ id }}
          message(id: "{nil}") {{ id }}
          getMatchPagination(userId: "{nil}", limit: 5) {{ hasNextPage endCursor items {{ id }} }}
          getMessagePagination(matchId: "{nil}", limit: 5) {{ hasNextPage endCursor items {{ id }} }}
          getProfile(userId: "{nil}") {{ user {{ id }} }}
          getTopPicks(userId: "{nil}") {{ user {{ id }} }}
          getQuotas(userId: "{nil}") {{ discoveryQuotas {{ likesLimit likesUsedToday }} }}
        }}"#
    );
    let req = graphql_request(&services, ctx, &query);
    let res = schema.execute(req).await;
    assert!(
        res.errors.is_empty(),
        "Query root smoke query failed: {:?}",
        res.errors
    );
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
    let err = svc
        .get_matches_for_user(Uuid::nil(), 5, Some(Uuid::nil()))
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        AppError::Validation(ref m) if m == "invalid cursor"
    ));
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
    let err = svc
        .get_messages_for_match(Uuid::nil(), 5, Some(Uuid::nil()))
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        AppError::Validation(ref m) if m == "invalid cursor"
    ));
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
    let subscription_svc = SubscriptionService::new(pool.clone());
    let svc = ActionService::new(pool, match_svc, subscription_svc);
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
    let subscription_svc = SubscriptionService::new(pool.clone());
    let action_svc = ActionService::new(pool.clone(), match_svc.clone(), subscription_svc);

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
async fn quota_like_under_limit_succeeds() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let actor = Uuid::new_v4();
    let target = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO vow.users (id, email, account_status, created_at, updated_at)
        VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now()),
               ($3, $4, 'activated'::vow.account_status_enum, now(), now())
        "#,
    )
    .bind(actor)
    .bind(format!("quota-actor-{}@test.vow", actor))
    .bind(target)
    .bind(format!("quota-target-{}@test.vow", target))
    .execute(&pool)
    .await
    .expect("insert users");
    let match_svc = MatchService::new(pool.clone());
    let subscription_svc = SubscriptionService::new(pool.clone());
    let action_svc = ActionService::new(pool.clone(), match_svc, subscription_svc);
    let action = action_svc
        .create_action(actor, target, ActionType::Like, Origin::SwipeDeck, None)
        .await
        .expect("first like should succeed");
    assert_eq!(action.actor_id, actor);
    assert_eq!(action.action_type, ActionType::Like);
}

#[tokio::test]
async fn quota_like_exceeded_returns_quota_exceeded() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let actor = Uuid::new_v4();
    let limit = FREE_DAILY_LIKES_LIMIT as usize;
    let mut target_ids = Vec::with_capacity(limit + 1);
    sqlx::query(
        "INSERT INTO vow.users (id, email, account_status, created_at, updated_at) VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now())",
    )
    .bind(actor)
    .bind(format!("quota-ex-actor-{}@test.vow", actor))
    .execute(&pool)
    .await
    .expect("insert actor");
    for i in 0..=limit {
        let t = Uuid::new_v4();
        target_ids.push(t);
        sqlx::query(
            "INSERT INTO vow.users (id, email, account_status, created_at, updated_at) VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now())",
        )
        .bind(t)
        .bind(format!("quota-ex-target-{}-{}@test.vow", i, t))
        .execute(&pool)
        .await
        .expect("insert target");
    }
    let match_svc = MatchService::new(pool.clone());
    let subscription_svc = SubscriptionService::new(pool.clone());
    let action_svc = ActionService::new(pool.clone(), match_svc, subscription_svc);
    for (i, &target_id) in target_ids.iter().take(limit).enumerate() {
        action_svc
            .create_action(actor, target_id, ActionType::Like, Origin::SwipeDeck, None)
            .await
            .unwrap_or_else(|e| panic!("like {} should succeed: {:?}", i + 1, e));
    }
    let err = action_svc
        .create_action(
            actor,
            target_ids[limit],
            ActionType::Like,
            Origin::SwipeDeck,
            None,
        )
        .await
        .expect_err("11th like (free limit 10) should fail");
    assert!(
        matches!(err, AppError::QuotaExceeded(_)),
        "expected QuotaExceeded, got {:?}",
        err
    );
}

#[tokio::test]
async fn quota_platinum_unlimited_likes_succeed() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let actor = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO vow.users (id, email, account_status, created_at, updated_at) VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now())",
    )
    .bind(actor)
    .bind(format!("quota-plat-actor-{}@test.vow", actor))
    .execute(&pool)
    .await
    .expect("insert actor");
    let expires_at = chrono::Utc::now() + chrono::Duration::days(30);
    sqlx::query(
        r#"
        INSERT INTO vow.subscriptions (id, user_id, tier, status, billing_cycle, expires_at, created_at)
        VALUES (gen_random_uuid(), $1, 'platinum'::vow.subscription_tier_enum, 'activated'::vow.subscription_status_enum, 'monthly'::vow.billing_cycle_enum, $2, now())
        "#,
    )
    .bind(actor)
    .bind(expires_at)
    .execute(&pool)
    .await
    .expect("insert platinum subscription");
    let match_svc = MatchService::new(pool.clone());
    let subscription_svc = SubscriptionService::new(pool.clone());
    let action_svc = ActionService::new(pool.clone(), match_svc, subscription_svc);
    let n = 15_usize;
    for i in 0..n {
        let t = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO vow.users (id, email, account_status, created_at, updated_at) VALUES ($1, $2, 'activated'::vow.account_status_enum, now(), now())",
        )
        .bind(t)
        .bind(format!("quota-plat-target-{}-{}@test.vow", i, t))
        .execute(&pool)
        .await
        .expect("insert target");
        action_svc
            .create_action(actor, t, ActionType::Like, Origin::SwipeDeck, None)
            .await
            .unwrap_or_else(|e| panic!("platinum like {} should succeed: {:?}", i + 1, e));
    }
    let count = repositories::support_repo::count_like_superlike_today(&pool, actor)
        .await
        .unwrap();
    assert_eq!(count, n as i64, "all likes counted");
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
    let ctx = graphql_ctx(&services, None);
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
    let ctx = graphql_ctx(&services, None);
    let req = graphql_request(&services, ctx, "{ me { id } }");
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("me"));
    }
}

#[tokio::test]
async fn schema_execute_get_match_pagination_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = graphql_ctx(&services, None);
    let req = graphql_request(
        &services,
        ctx,
        r#"{ getMatchPagination(userId: "00000000-0000-0000-0000-000000000000", limit: 10) { items { id } hasNextPage endCursor } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
    if let async_graphql::Value::Object(ref obj) = res.data {
        assert!(obj.contains_key("getMatchPagination"));
    }
}

#[tokio::test]
async fn schema_execute_get_message_pagination_empty() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = graphql_ctx(&services, None);
    let req = graphql_request(
        &services,
        ctx,
        r#"{ getMessagePagination(matchId: "00000000-0000-0000-0000-000000000000", limit: 10) { items { id } hasNextPage endCursor } }"#,
    );
    let res = schema.execute(req).await;
    assert!(res.errors.is_empty());
}

#[tokio::test]
async fn schema_execute_get_discovery_pagination_unauthorized_when_no_user() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = graphql_ctx(&services, None);
    let req = graphql_request(
        &services,
        ctx,
        r#"{ getDiscoveryPagination(limit: 5, after: null) { items { user { id } } hasNextPage endCursor } }"#,
    );
    let res = schema.execute(req).await;
    assert!(!res.errors.is_empty());
}

#[tokio::test]
async fn schema_sdl_contains_discovery_candidates_page_shape() {
    // Build schema without requiring a live DB connection.
    let pool = sqlx::PgPool::connect_lazy("postgres://localhost/test").expect("lazy pool");
    let services = router::make_services(pool);
    let schema = schema::build_schema(services);
    let sdl = schema.sdl();

    assert!(
        sdl.contains("getDiscoveryPagination"),
        "SDL missing getDiscoveryPagination"
    );
    assert!(
        sdl.contains("type DiscoveryPagination"),
        "SDL missing DiscoveryPagination type"
    );
    assert!(
        sdl.contains("type MatchPagination"),
        "SDL missing MatchPagination type"
    );
    assert!(
        sdl.contains("type MessagePagination"),
        "SDL missing MessagePagination type"
    );
    assert!(sdl.contains("getProfile"), "SDL missing getProfile query");
    assert!(sdl.contains("getTopPicks"), "SDL missing getTopPicks query");
    assert!(sdl.contains("getQuotas"), "SDL missing getQuotas query");

    // Legacy fields/types should not be publicly exposed anymore.
    assert!(
        !sdl.contains("discoveryCandidates"),
        "SDL still exposes legacy discoveryCandidates"
    );
    assert!(
        !sdl.contains("matchesForUser"),
        "SDL still exposes legacy matchesForUser"
    );
    assert!(
        !sdl.contains("messagesForMatch"),
        "SDL still exposes legacy messagesForMatch"
    );
    assert!(
        !sdl.contains("topPicksForUser"),
        "SDL still exposes legacy topPicksForUser"
    );
    assert!(
        !sdl.contains("myDailyQuota"),
        "SDL still exposes legacy myDailyQuota"
    );
    assert!(
        !sdl.contains("type DiscoveryPage"),
        "SDL still exposes legacy DiscoveryPage type"
    );
}

#[tokio::test]
async fn schema_execute_media_and_message_queries() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let services = router::make_services(pool);
    let schema = schema::build_schema(services.clone());
    let ctx = graphql_ctx(&services, None);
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

async fn insert_user(
    pool: &sqlx::PgPool,
    id: Uuid,
    location_wkt: Option<&str>,
    updated_at_offset_seconds: i64,
) {
    sqlx::query(
        r#"
        INSERT INTO vow.users (id, account_status, is_deleted, location, created_at, updated_at)
        VALUES (
            $1,
            'activated'::vow.account_status_enum,
            false,
            CASE WHEN $2 IS NULL THEN NULL ELSE ST_GeogFromText($2) END,
            now(),
            now() - ($3 * interval '1 second')
        )
        "#,
    )
    .bind(id)
    .bind(location_wkt)
    .bind(updated_at_offset_seconds)
    .execute(pool)
    .await
    .expect("insert user");
}

async fn insert_profile(pool: &sqlx::PgPool, id: Uuid, age_years: i32, gender: &str) {
    sqlx::query(
        r#"
        INSERT INTO vow.profiles (user_id, full_name, birth_date, gender)
        VALUES (
            $1,
            $2,
            (current_date - make_interval(years => $3))::date,
            $4::vow.gender_enum
        )
        "#,
    )
    .bind(id)
    .bind(format!("user-{}", id))
    .bind(age_years)
    .bind(gender)
    .execute(pool)
    .await
    .expect("insert profile");
}

struct DiscoveryFiltersSeed<'a> {
    min_age: i32,
    max_age: i32,
    age_flexible: bool,
    max_distance: i32,
    distance_flexible: bool,
    interested_in: &'a str,
}

async fn insert_discovery_filters(
    pool: &sqlx::PgPool,
    user_id: Uuid,
    params: &DiscoveryFiltersSeed<'_>,
) {
    sqlx::query(
        r#"
        INSERT INTO vow.discovery_filters (
            user_id, min_age, max_age, age_flexible, max_distance, distance_flexible, interested_in, updated_at
        )
        VALUES ($1,$2,$3,$4,$5,$6,$7::vow.interested_in_enum, now())
        "#,
    )
    .bind(user_id)
    .bind(params.min_age)
    .bind(params.max_age)
    .bind(params.age_flexible)
    .bind(params.max_distance)
    .bind(params.distance_flexible)
    .bind(params.interested_in)
    .execute(pool)
    .await
    .expect("insert discovery_filters");
}

async fn insert_action(pool: &sqlx::PgPool, actor_id: Uuid, target_id: Uuid, action_type: &str) {
    sqlx::query(
        r#"
        INSERT INTO vow.actions (actor_id, target_id, action_type, origin)
        VALUES (
            $1,
            $2,
            $3::vow.action_type_enum,
            'swipe_deck'::vow.origin_enum
        )
        "#,
    )
    .bind(actor_id)
    .bind(target_id)
    .bind(action_type)
    .execute(pool)
    .await
    .expect("insert action");
}

// ── Discovery test isolation ────────────────────────────────────────
// Discovery tests assert exact candidate counts, so they must not see
// rows inserted by sibling tests.  A shared mutex serialises them and
// each test truncates the tables it depends on before running.

static DISCOVERY_LOCK: OnceLock<tokio::sync::Mutex<()>> = OnceLock::new();

fn discovery_lock() -> &'static tokio::sync::Mutex<()> {
    DISCOVERY_LOCK.get_or_init(|| tokio::sync::Mutex::new(()))
}

async fn cleanup_discovery_tables(pool: &sqlx::PgPool) {
    // Only profiles need cleaning: the discovery SQL starts with
    //   FROM vow.profiles p JOIN vow.users …
    // so stale profiles are the sole source of phantom candidates.
    // Actions and discovery_filters are keyed on per-test UUIDs and
    // cannot collide.  Leaving vow.actions untouched avoids a race
    // with concurrent non-discovery tests (e.g. quota tests).
    sqlx::query("DELETE FROM vow.profiles")
        .execute(pool)
        .await
        .expect("cleanup profiles");
}

#[tokio::test]
async fn discovery_service_excludes_like_and_pass() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current = Uuid::new_v4();
    let candidate = Uuid::new_v4();

    insert_user(&pool, current, None, 0).await;
    insert_user(&pool, candidate, None, 10).await;
    insert_profile(&pool, candidate, 25, "male").await;
    insert_discovery_filters(
        &pool,
        current,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;

    insert_action(&pool, current, candidate, "like").await;

    let page = svc.get_candidates(current, 10, None).await.unwrap();
    assert!(page.items.is_empty());
}

#[tokio::test]
async fn discovery_service_excludes_blocked_bidirectional() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current = Uuid::new_v4();
    let candidate = Uuid::new_v4();

    insert_user(&pool, current, None, 0).await;
    insert_user(&pool, candidate, None, 10).await;
    insert_profile(&pool, candidate, 25, "male").await;
    insert_discovery_filters(
        &pool,
        current,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;

    // Candidate blocked the current user => should be excluded.
    insert_action(&pool, candidate, current, "block").await;

    let page = svc.get_candidates(current, 10, None).await.unwrap();
    assert!(page.items.is_empty());
}

#[tokio::test]
async fn discovery_service_respects_interested_in() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current = Uuid::new_v4();
    let male = Uuid::new_v4();
    let female = Uuid::new_v4();

    insert_user(&pool, current, None, 0).await;
    insert_user(&pool, male, None, 10).await;
    insert_user(&pool, female, None, 9).await;
    insert_profile(&pool, male, 25, "male").await;
    insert_profile(&pool, female, 25, "female").await;
    insert_discovery_filters(
        &pool,
        current,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "men",
        },
    )
    .await;

    let page = svc.get_candidates(current, 10, None).await.unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].user_id, male);
}

#[tokio::test]
async fn discovery_service_age_flexible_expands_max_age() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current_strict = Uuid::new_v4();
    let current_flex = Uuid::new_v4();
    let candidate = Uuid::new_v4();

    // Candidate is age 29.
    insert_user(&pool, current_strict, None, 0).await;
    insert_user(&pool, current_flex, None, 0).await;
    insert_user(&pool, candidate, None, 10).await;
    insert_profile(&pool, candidate, 29, "male").await;

    // Strict: 20..25 => should exclude age 29.
    insert_discovery_filters(
        &pool,
        current_strict,
        &DiscoveryFiltersSeed {
            min_age: 20,
            max_age: 25,
            age_flexible: false,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;
    // Flexible: max_age + 5 => 20..30 => should include age 29.
    insert_discovery_filters(
        &pool,
        current_flex,
        &DiscoveryFiltersSeed {
            min_age: 20,
            max_age: 25,
            age_flexible: true,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;

    let strict_page = svc.get_candidates(current_strict, 10, None).await.unwrap();
    assert!(strict_page.items.is_empty());

    let flex_page = svc.get_candidates(current_flex, 10, None).await.unwrap();
    assert_eq!(flex_page.items.len(), 1);
    assert_eq!(flex_page.items[0].user_id, candidate);
}

#[tokio::test]
async fn discovery_service_distance_flexible_expands_max_distance() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current_strict = Uuid::new_v4();
    let current_flex = Uuid::new_v4();
    let candidate = Uuid::new_v4();

    // Candidate ~11km away (0,0) -> (0,0.1)
    insert_user(&pool, current_strict, Some("SRID=4326;POINT(0 0)"), 0).await;
    insert_user(&pool, current_flex, Some("SRID=4326;POINT(0 0)"), 0).await;
    insert_user(&pool, candidate, Some("SRID=4326;POINT(0 0.1)"), 10).await;

    insert_profile(&pool, candidate, 25, "male").await;

    // strict max_distance = 8km
    insert_discovery_filters(
        &pool,
        current_strict,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 8,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;
    // flex max_distance = 8km * 2 => 16km
    insert_discovery_filters(
        &pool,
        current_flex,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 8,
            distance_flexible: true,
            interested_in: "everyone",
        },
    )
    .await;

    let strict_page = svc.get_candidates(current_strict, 10, None).await.unwrap();
    assert!(strict_page.items.is_empty());

    let flex_page = svc.get_candidates(current_flex, 10, None).await.unwrap();
    assert_eq!(flex_page.items.len(), 1);
    assert_eq!(flex_page.items[0].user_id, candidate);
}

#[tokio::test]
async fn discovery_service_pagination_cursor() {
    let Some(pool) = test_helpers::test_pool().await else {
        return;
    };
    let _guard = discovery_lock().lock().await;
    cleanup_discovery_tables(&pool).await;
    let svc = DiscoveryService::new(pool.clone());

    let current = Uuid::new_v4();

    insert_user(&pool, current, None, 0).await;
    // Disable distance filtering.
    insert_discovery_filters(
        &pool,
        current,
        &DiscoveryFiltersSeed {
            min_age: 18,
            max_age: 100,
            age_flexible: false,
            max_distance: 0,
            distance_flexible: false,
            interested_in: "everyone",
        },
    )
    .await;

    let cand_1 = Uuid::new_v4();
    let cand_2 = Uuid::new_v4();
    let cand_3 = Uuid::new_v4();

    insert_user(&pool, cand_1, None, 0).await; // newest
    insert_user(&pool, cand_2, None, 50).await;
    insert_user(&pool, cand_3, None, 100).await; // oldest

    insert_profile(&pool, cand_1, 25, "male").await;
    insert_profile(&pool, cand_2, 25, "male").await;
    insert_profile(&pool, cand_3, 25, "male").await;

    let page1 = svc.get_candidates(current, 2, None).await.unwrap();
    assert_eq!(page1.items.len(), 2);
    assert!(page1.has_next_page);
    assert_eq!(page1.end_cursor, page1.items[1].user_id.to_string());

    let after = Some(page1.items[1].user_id);
    let page2 = svc.get_candidates(current, 2, after).await.unwrap();
    assert_eq!(page2.items.len(), 1);
    assert!(!page2.has_next_page);
}

/// WebSocket client subscribed as user B receives `new_message` when user A sends via GraphQL.
#[tokio::test]
async fn websocket_receives_new_message_after_graphql_send() {
    use crate::auth::JwtValidator;
    use futures_util::{SinkExt, StreamExt};
    use jsonwebtoken::{encode, Algorithm, DecodingKey, EncodingKey, Header};
    use rsa::pkcs1::EncodeRsaPublicKey;
    use rsa::pkcs8::EncodePrivateKey;
    use rsa::rand_core::OsRng;
    use rsa::RsaPrivateKey;
    use tokio::net::TcpListener;
    use tokio_tungstenite::connect_async;
    use tokio_tungstenite::tungstenite::protocol::Message as WsMessage;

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
    .bind(format!("ws-a-{}@test.vow", user_a))
    .bind(user_b)
    .bind(format!("ws-b-{}@test.vow", user_b))
    .execute(&pool)
    .await
    .expect("insert users");

    let match_svc = MatchService::new(pool.clone());
    let m = match_svc
        .create_match(user_a, user_b, 1.0)
        .await
        .expect("create match");
    let match_id = m.id;

    let mut rng = OsRng;
    let private_key = RsaPrivateKey::new(&mut rng, 2048).expect("rsa");
    let private_pem = private_key
        .to_pkcs8_pem(rsa::pkcs8::LineEnding::LF)
        .expect("priv pem")
        .to_string();
    let public_pem = private_key
        .to_public_key()
        .to_pkcs1_pem(rsa::pkcs1::LineEnding::LF)
        .expect("pub pem")
        .to_string();
    let enc = EncodingKey::from_rsa_pem(private_pem.as_bytes()).expect("enc key");
    let dec = DecodingKey::from_rsa_pem(public_pem.as_bytes()).expect("dec key");
    let jwt = JwtValidator::from_decoding_keys(vec![dec], "vow-identity", "vow");

    #[derive(serde::Serialize)]
    struct Claims {
        sub: String,
        exp: i64,
        iss: &'static str,
        aud: &'static str,
    }
    let token_b = encode(
        &Header::new(Algorithm::RS256),
        &Claims {
            sub: user_b.to_string(),
            exp: chrono::Utc::now().timestamp() + 3600,
            iss: "vow-identity",
            aud: "vow",
        },
        &enc,
    )
    .expect("mint B");

    let services = router::make_services(pool.clone());
    let schema = schema::build_schema(services.clone());
    let state = router::build_app_state(schema, services.clone(), pool, Some(jwt));

    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr = listener.local_addr().unwrap();
    let app = router::build_router(state.clone());
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;

    let ws_url = format!("ws://127.0.0.1:{}/ws?token={}", addr.port(), token_b);
    let (mut ws, _) = connect_async(ws_url.as_str()).await.expect("ws connect");

    let sub = serde_json::json!({"type": "subscribe", "match_id": match_id}).to_string();
    ws.send(WsMessage::Text(sub.into()))
        .await
        .expect("send subscribe");

    let msg = ws.next().await.expect("frame").expect("ok");
    match msg {
        WsMessage::Text(t) => {
            let t = t.to_string();
            let v: serde_json::Value = serde_json::from_str(&t).expect("json");
            assert_eq!(v.get("type").and_then(|x| x.as_str()), Some("subscribed"));
        }
        other => panic!("expected Text subscribed, got {:?}", other),
    }

    let gql_msg = format!(
        r#"mutation {{
          sendMessage(input: {{
            matchId: "{}",
            senderId: "{}",
            parentMessageId: null,
            contentType: "text",
            body: "hello from ws test"
          }}) {{ id body }}
        }}"#,
        match_id, user_a
    );
    let ctx = GraphQLContext::new(
        Uuid::new_v4().to_string(),
        Uuid::new_v4().to_string(),
        Some(user_a),
        services.clone(),
        state.ws_hub.clone(),
    );
    let req = graphql_request(&services, ctx, &gql_msg);
    let res = state.schema.execute(req).await;
    assert!(
        res.errors.is_empty(),
        "sendMessage errors: {:?}",
        res.errors
    );

    let msg2 = tokio::time::timeout(std::time::Duration::from_secs(5), ws.next())
        .await
        .expect("timeout ws recv")
        .expect("frame")
        .expect("ws ok");
    match msg2 {
        WsMessage::Text(t) => {
            let t = t.to_string();
            let v: serde_json::Value = serde_json::from_str(&t).expect("json");
            assert_eq!(v.get("type").and_then(|x| x.as_str()), Some("new_message"));
            assert_eq!(v["match_id"], serde_json::json!(match_id));
        }
        other => panic!("expected Text new_message, got {:?}", other),
    }
}
