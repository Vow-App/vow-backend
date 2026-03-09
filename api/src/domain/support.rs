//! Supporting tables: achievements, badges, blocked_contacts, premium_filters, premium_plus_filters, profile_questions, top_picks

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::{
    AchievementKind, Badge, EducationLevel, RelationshipIntent,
    AppSettingsLanguage, FamilyPlan, Smoking, Drinking, Pet, ZodiacSign,
};

/// vow.achievements (create-data.sql L372-380)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Achievement {
    pub id: Uuid,
    pub user_id: Uuid,
    pub kind: Vec<AchievementKind>,
    pub progress: Option<i32>,
    pub goal: Option<i32>,
    pub unlocked_at: DateTime<Utc>,
}

/// vow.badges (L418-425). Column "name" is badge_enum[].
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BadgeRecord {
    pub id: Uuid,
    pub user_id: Uuid,
    #[sqlx(rename = "name")]
    pub badge_kinds: Vec<Badge>,
    pub unlocked_at: DateTime<Utc>,
}

/// vow.blocked_contacts (L427-434)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct BlockedContact {
    pub id: Uuid,
    pub user_id: Uuid,
    pub phone_hash: String,
    pub created_at: DateTime<Utc>,
}

/// vow.premium_filters (L536-545)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PremiumFilters {
    pub user_id: Uuid,
    pub min_height: Option<i32>,
    pub max_height: Option<i32>,
    pub required_education: Option<EducationLevel>,
    pub required_verified_status: bool,
    pub required_languages: Option<Vec<AppSettingsLanguage>>,
    pub required_relationship_intent: Option<RelationshipIntent>,
}

/// vow.premium_plus_filters (L547-556)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PremiumPlusFilters {
    pub user_id: Uuid,
    pub required_zodiac_sign: Option<Vec<ZodiacSign>>,
    pub required_smoking_habit: Option<Vec<Smoking>>,
    pub required_drinking_habit: Option<Vec<Drinking>>,
    pub required_family_plans: Option<Vec<FamilyPlan>>,
    pub required_pets: Option<Vec<Pet>>,
}

/// vow.profile_questions (L580-585). No PK in DDL.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProfileQuestion {
    pub user_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
    pub content: serde_json::Value,
}

/// vow.top_picks (L598-606)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct TopPick {
    pub user_id: Uuid,
    pub suggested_user_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocked_contact_serde_roundtrip() {
        let b = BlockedContact {
            id: Uuid::nil(),
            user_id: Uuid::nil(),
            phone_hash: "abc123".into(),
            created_at: Utc::now(),
        };
        let j = serde_json::to_string(&b).unwrap();
        let _: BlockedContact = serde_json::from_str(&j).unwrap();
    }
}
