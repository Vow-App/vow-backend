//! vow.profiles and related (habits, lifestyle_preferences, discovery_filters, etc.)

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::{
    AppSettingsLanguage, AppSettingsThemeMode, AutoplayVideo, CommunicationPref, DistanceUnit,
    Drinking, EducationLevel, FamilyPlan, Gender, InterestedIn, LoveLanguage, MeasurementUnit,
    Origin, PersonalityType, RelationshipIntent, RelationshipType, SexualOrientation, Smoking,
    Sport, VideoGame, ZodiacSign,
};

/// vow.profiles (create-data.sql L558-578)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Profile {
    pub user_id: Uuid,
    pub full_name: String,
    pub bio: Option<String>,
    pub birth_date: NaiveDate,
    pub gender: Gender,
    pub city: Option<String>,
    /// vow.country_code_enum stored as text
    pub country: Option<String>,
    /// pronoun_enum[] — stored as text[] for SQLx compatibility
    pub pronoun: Option<Vec<String>>,
    pub height: Option<i32>,
    pub fun_fact: Option<serde_json::Value>,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub school: Option<String>,
    pub education_level: Option<EducationLevel>,
    /// app_settings_language_enum[] — stored as text[] for SQLx
    pub spoken_languages: Option<Vec<String>>,
    pub interests: Option<serde_json::Value>,
}

/// vow.habits (L457-466)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Habits {
    pub user_id: Uuid,
    pub smoking: Option<Smoking>,
    pub drinking: Option<Drinking>,
    pub drugs: bool,
    pub sports: Option<Sport>,
    /// pet_enum[] — stored as text[] for SQLx compatibility
    pub pets: Option<Vec<String>>,
}

/// vow.lifestyle_preferences (L468-480)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LifestylePreferences {
    pub user_id: Uuid,
    pub relationship_intent: Option<RelationshipIntent>,
    pub relationship_type: Option<Vec<RelationshipType>>,
    pub sexual_orientation: Option<Vec<SexualOrientation>>,
    pub family_plan: Option<FamilyPlan>,
    pub personality_type: Option<PersonalityType>,
    pub communication_pref: Option<CommunicationPref>,
    pub love_language: Option<LoveLanguage>,
    pub video_game: Option<VideoGame>,
    pub zodiac_sign: Option<ZodiacSign>,
}

/// vow.discovery_filters (L444-455)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DiscoveryFilters {
    pub user_id: Uuid,
    pub min_age: i32,
    pub max_age: i32,
    pub age_flexible: bool,
    pub max_distance: i32,
    pub distance_flexible: bool,
    pub interested_in: InterestedIn,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

/// vow.app_settings (L395-406)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AppSettings {
    pub user_id: Uuid,
    pub language: AppSettingsLanguage,
    pub theme_mode: AppSettingsThemeMode,
    pub measurement_unit: MeasurementUnit,
    pub distance_unit: DistanceUnit,
    pub notifications: Option<serde_json::Value>,
    pub is_ghost_mode: bool,
    pub autoplay_videos: AutoplayVideo,
}

/// vow.authentication (L408-416)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Authentication {
    pub user_id: Uuid,
    pub login: String,
    pub password_hash: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// vow.daily_quotas (L436-442)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DailyQuota {
    pub user_id: Uuid,
    pub swipe_count: i32,
    pub origin: Origin,
    pub last_reset: Option<chrono::DateTime<chrono::Utc>>,
}

/// vow.user_wallets (L608-616)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct UserWallet {
    pub user_id: Uuid,
    pub super_likes_count: i32,
    pub super_messages_count: i32,
    pub boosts_count: i32,
    pub reverts_count: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_serde_roundtrip() {
        let p = Profile {
            user_id: Uuid::nil(),
            full_name: "Jane".into(),
            bio: None,
            birth_date: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
            gender: Gender::Female,
            city: Some("Paris".into()),
            country: Some("fra".into()),
            pronoun: None,
            height: Some(165),
            fun_fact: None,
            job_title: None,
            company: None,
            school: None,
            education_level: Some(EducationLevel::Bachelor),
            spoken_languages: Some(vec!["en".to_string()]),
            interests: None,
        };
        let j = serde_json::to_string(&p).unwrap();
        let _: Profile = serde_json::from_str(&j).unwrap();
    }
}
