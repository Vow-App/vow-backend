use async_graphql::{Context, Enum, InputObject, Object, SimpleObject, Union, ID, Result};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use crate::domain::models::{User, Authentication, UserWallet, DailyQuota, BlockedContact};
use crate::domain::enums::AccountStatus;
use crate::graphql::types::common::*;
use crate::services::UserService;

// GraphQL User Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLUser {
    pub id: GraphQLID,
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub is_verified: bool,
    pub account_status: AccountStatus,
    pub location: Option<GeoLocation>,
    pub is_deleted: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for GraphQLUser {
    fn from(user: User) -> Self {
        Self {
            id: GraphQLID(user.id),
            email: user.email,
            phone_number: user.phone_number,
            is_verified: user.is_verified,
            account_status: user.account_status,
            location: user.location.map(|loc| GeoLocation {
                point: GeoPoint {
                    latitude: loc.y(),
                    longitude: loc.x(),
                },
                city: None, // Would need additional query
                country: None, // Would need additional query
            }),
            is_deleted: user.is_deleted,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

// GraphQL Authentication Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLAuthentication {
    pub user_id: GraphQLID,
    pub login: String,
    pub created_at: DateTime<Utc>,
}

impl From<Authentication> for GraphQLAuthentication {
    fn from(auth: Authentication) -> Self {
        Self {
            user_id: GraphQLID(auth.user_id),
            login: auth.login,
            created_at: auth.created_at,
        }
    }
}

// GraphQL User Wallet Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLUserWallet {
    pub user_id: GraphQLID,
    pub super_likes_count: i32,
    pub super_messages_count: i32,
    pub boosts_count: i32,
    pub reverts_count: i32,
}

impl From<UserWallet> for GraphQLUserWallet {
    fn from(wallet: UserWallet) -> Self {
        Self {
            user_id: GraphQLID(wallet.user_id),
            super_likes_count: wallet.super_likes_count,
            super_messages_count: wallet.super_messages_count,
            boosts_count: wallet.boosts_count,
            reverts_count: wallet.reverts_count,
        }
    }
}

// GraphQL Daily Quota Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLDailyQuota {
    pub user_id: GraphQLID,
    pub swipe_count: i32,
    pub last_reset: DateTime<Utc>,
}

impl From<DailyQuota> for GraphQLDailyQuota {
    fn from(quota: DailyQuota) -> Self {
        Self {
            user_id: GraphQLID(quota.user_id),
            swipe_count: quota.swipe_count,
            last_reset: quota.last_reset,
        }
    }
}

// GraphQL Blocked Contact Type
#[derive(Debug, Clone, SimpleObject)]
pub struct GraphQLBlockedContact {
    pub id: GraphQLID,
    pub user_id: GraphQLID,
    pub phone_hash: String,
    pub created_at: DateTime<Utc>,
}

impl From<BlockedContact> for GraphQLBlockedContact {
    fn from(contact: BlockedContact) -> Self {
        Self {
            id: GraphQLID(contact.id),
            user_id: GraphQLID(contact.user_id),
            phone_hash: contact.phone_hash,
            created_at: contact.created_at,
        }
    }
}

// Input Types
#[derive(Debug, Clone, InputObject)]
pub struct UserInput {
    pub email: Option<String>,
    pub phone_number: Option<String>,
    pub location: Option<LocationInput>,
}

#[derive(Debug, Clone, InputObject)]
pub struct SignupInput {
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub birth_date: chrono::NaiveDate,
    pub gender: crate::domain::enums::Gender,
    pub bio: Option<String>,
}

#[derive(Debug, Clone, InputObject)]
pub struct LoginInput {
    pub login: String,
    pub password: String,
}

#[derive(Debug, Clone, InputObject)]
pub struct UpdateUserInput {
    pub email: Option<String>,
    pub full_name: Option<String>,
    pub bio: Option<String>,
    pub birth_date: Option<chrono::NaiveDate>,
    pub gender: Option<crate::domain::enums::Gender>,
}

#[derive(Debug, Clone, InputObject)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, InputObject)]
pub struct ResetPasswordInput {
    pub email: String,
    pub reset_token: String,
    pub new_password: String,
}

#[derive(Debug, Clone, InputObject)]
pub struct BlockContactInput {
    pub phone_number: String,
}

#[derive(Debug, Clone, InputObject)]
pub struct UpdateLocationInput {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, InputObject)]
pub struct NearbyUsersInput {
    pub latitude: f64,
    pub longitude: f64,
    pub max_distance_km: Option<i32>,
    pub first: Option<i32>,
    pub after: Option<String>,
}

// Response Types
#[derive(Debug, Clone, SimpleObject)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub user: GraphQLUser,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct VerifyResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct NearbyUsersResponse {
    pub users: Connection<GraphQLUser>,
    pub total_count: i64,
}

// User Resolvers
#[derive(Default)]
pub struct UserQuery;

#[Object]
impl UserQuery {
    async fn me(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUser>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let user = user_service.get_user(user_id).await?;
        Ok(Some(GraphQLUser::from(user)))
    }

    async fn user(
        &self,
        ctx: &Context<'_>,
        id: ID,
    ) -> Result<Option<GraphQLUser>, crate::errors::AppError> {
        let _user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let uuid = Uuid::parse_str(&id)
            .map_err(|_| crate::errors::AppError::bad_request("Invalid user ID"))?;

        let user = user_service.get_user(uuid).await?;
        Ok(Some(GraphQLUser::from(user)))
    }

    async fn nearby_users(
        &self,
        ctx: &Context<'_>,
        input: NearbyUsersInput,
    ) -> Result<NearbyUsersResponse, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let users = user_service.get_nearby_users(
            user_id,
            input.latitude,
            input.longitude,
            input.max_distance_km.unwrap_or(50),
            input.first.unwrap_or(20),
            0, // offset - would need cursor parsing
        ).await?;

        let edges = users.into_iter().enumerate().map(|(index, user)| Edge {
            node: GraphQLUser::from(user),
            cursor: index.to_string(),
        }).collect();

        let connection = Connection {
            edges,
            page_info: PageInfo {
                has_next_page: false,
                has_previous_page: false,
                start_cursor: Some("0".to_string()),
                end_cursor: Some((users.len() - 1).to_string()),
            },
        };

        Ok(NearbyUsersResponse {
            users: connection,
            total_count: users.len() as i64,
        })
    }

    async fn wallet(&self, ctx: &Context<'_>) -> Result<Option<GraphQLUserWallet>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let wallet = user_service.get_user_wallet(user_id).await?;
        Ok(Some(GraphQLUserWallet::from(wallet)))
    }

    async fn daily_quota(&self, ctx: &Context<'_>) -> Result<Option<GraphQLDailyQuota>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let quota = user_service.get_daily_quota(user_id).await?;
        Ok(Some(GraphQLDailyQuota::from(quota)))
    }

    async fn blocked_contacts(&self, ctx: &Context<'_>) -> Result<Vec<GraphQLBlockedContact>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let contacts = user_service.get_blocked_contacts(user_id).await?;
        Ok(contacts.into_iter().map(GraphQLBlockedContact::from).collect())
    }
}

#[derive(Default)]
pub struct UserMutation;

#[Object]
impl UserMutation {
    async fn signup(
        &self,
        ctx: &Context<'_>,
        input: SignupInput,
    ) -> Result<AuthResponse, crate::errors::AppError> {
        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::SignupInput {
            email: input.email,
            password: input.password,
            full_name: input.full_name,
            birth_date: input.birth_date,
            gender: input.gender,
            bio: input.bio,
        };

        let auth_response = user_service.signup(request).await?;
        Ok(AuthResponse {
            access_token: auth_response.access_token,
            refresh_token: auth_response.refresh_token,
            user: GraphQLUser::from(auth_response.user),
        })
    }

    async fn login(
        &self,
        ctx: &Context<'_>,
        input: LoginInput,
    ) -> Result<AuthResponse, crate::errors::AppError> {
        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::LoginInput {
            login: input.login,
            password: input.password,
        };

        let auth_response = user_service.login(request).await?;
        Ok(AuthResponse {
            access_token: auth_response.access_token,
            refresh_token: auth_response.refresh_token,
            user: GraphQLUser::from(auth_response.user),
        })
    }

    async fn update_user(
        &self,
        ctx: &Context<'_>,
        input: UpdateUserInput,
    ) -> Result<Option<GraphQLUser>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::UpdateUserInput {
            email: input.email,
            full_name: input.full_name,
            bio: input.bio,
            birth_date: input.birth_date,
            gender: input.gender,
        };

        let user = user_service.update_user(user_id, request).await?;
        Ok(Some(GraphQLUser::from(user)))
    }

    async fn change_password(
        &self,
        ctx: &Context<'_>,
        input: ChangePasswordInput,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::ChangePasswordRequest {
            current_password: input.current_password,
            new_password: input.new_password,
        };

        user_service.change_password(user_id, request).await?;
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn reset_password(
        &self,
        ctx: &Context<'_>,
        input: ResetPasswordInput,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::ResetPasswordRequest {
            email: input.email,
            reset_token: input.reset_token,
            new_password: input.new_password,
        };

        user_service.reset_password(request).await?;
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn block_contact(
        &self,
        ctx: &Context<'_>,
        input: BlockContactInput,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::BlockContactRequest {
            phone_number: input.phone_number,
        };

        user_service.block_contact(user_id, request).await?;
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }

    async fn update_location(
        &self,
        ctx: &Context<'_>,
        input: UpdateLocationInput,
    ) -> Result<MutationResponse<bool>, crate::errors::AppError> {
        let user_id = ctx.data::<crate::graphql::context::AppContext>()
            .ok_or_else(|| crate::errors::AppError::unauthorized("No context found"))?
            .user_id;

        let user_service = ctx.data::<UserService>()
            .ok_or_else(|| crate::errors::AppError::internal("UserService not found"))?;

        let request = crate::dto::requests::UpdateLocationRequest {
            latitude: input.latitude,
            longitude: input.longitude,
        };

        user_service.update_location(user_id, request).await?;
        Ok(MutationResponse {
            success: true,
            data: Some(true),
            errors: None,
        })
    }
}
