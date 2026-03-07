use chrono::{DateTime, Utc};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::domain::enums::{
    AppSettingsLanguage, CountryCode, EducationLevel, Gender, Pronoun,
};

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Profile {
    pub user_id: Uuid,
    pub full_name: String,
    pub bio: Option<String>,
    pub birth_date: NaiveDate,
    pub gender: Gender,
    pub city: Option<String>,
    pub country: Option<CountryCode>,
    pub pronoun: Vec<Pronoun>,
    pub height: Option<i32>,
    pub fun_fact: Option<serde_json::Value>,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub school: Option<String>,
    pub education_level: Option<EducationLevel>,
    pub spoken_languages: Vec<AppSettingsLanguage>,
    pub interests: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ProfileQuestion {
    pub user_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub content: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Habit {
    pub user_id: Uuid,
    pub smoking: Option<crate::domain::enums::Smoking>,
    pub drinking: Option<crate::domain::enums::Drinking>,
    pub drugs: bool,
    pub sports: Option<crate::domain::enums::Sport>,
    pub pets: Vec<crate::domain::enums::Pet>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LifestylePreference {
    pub user_id: Uuid,
    pub relationship_intent: Option<crate::domain::enums::RelationshipIntent>,
    pub relationship_type: Vec<crate::domain::enums::RelationshipType>,
    pub sexual_orientation: Vec<crate::domain::enums::SexualOrientation>,
    pub family_plan: Option<crate::domain::enums::FamilyPlan>,
    pub personality_type: Option<crate::domain::enums::PersonalityType>,
    pub communication_pref: Option<crate::domain::enums::CommunicationPref>,
    pub love_language: Option<crate::domain::enums::LoveLanguage>,
    pub video_game: Option<crate::domain::enums::VideoGame>,
    pub zodiac_sign: Option<crate::domain::enums::ZodiacSign>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct AppSettings {
    pub user_id: Uuid,
    pub language: AppSettingsLanguage,
    pub theme_mode: crate::domain::enums::AppSettingsThemeMode,
    pub measurement_unit: crate::domain::enums::MeasurementUnit,
    pub distance_unit: crate::domain::enums::DistanceUnit,
    pub notifications: Option<serde_json::Value>,
    pub is_ghost_mode: bool,
    pub autoplay_videos: crate::domain::enums::AutoplayVideo,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DiscoveryFilter {
    pub user_id: Uuid,
    pub min_age: i32,
    pub max_age: i32,
    pub age_flexible: bool,
    pub max_distance: i32,
    pub distance_flexible: bool,
    pub interested_in: crate::domain::enums::InterestedIn,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PremiumFilter {
    pub user_id: Uuid,
    pub min_height: Option<i32>,
    pub max_height: Option<i32>,
    pub required_education: Option<EducationLevel>,
    pub required_verified_status: bool,
    pub required_languages: Vec<AppSettingsLanguage>,
    pub required_relationship_intent: Option<crate::domain::enums::RelationshipIntent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PremiumPlusFilter {
    pub user_id: Uuid,
    pub required_zodiac_sign: Vec<crate::domain::enums::ZodiacSign>,
    pub required_smoking_habit: Vec<crate::domain::enums::Smoking>,
    pub required_drinking_habit: Vec<crate::domain::enums::Drinking>,
    pub required_family_plans: Vec<crate::domain::enums::FamilyPlan>,
    pub required_pets: Vec<crate::domain::enums::Pet>,
}
