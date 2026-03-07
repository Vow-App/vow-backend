use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::domain::enums::{
    AppSettingsLanguage, AppSettingsThemeMode, AutoplayVideo, CommunicationPref,
    CountryCode, DistanceUnit, Drinking, EducationLevel, FamilyPlan, Gender,
    InterestedIn, LoveLanguage, MeasurementUnit, PersonalityType, Pet, Pronoun,
    RelationshipIntent, RelationshipType, SexualOrientation, Smoking, Sport, VideoGame, ZodiacSign,
};

#[derive(Debug, Deserialize, Validate)]
pub struct CreateProfileRequest {
    #[validate(length(min = 2, max = 50))]
    pub full_name: String,
    
    pub birth_date: chrono::NaiveDate,
    pub gender: Gender,
    
    #[validate(length(max = 100))]
    pub bio: Option<String>,
    
    #[validate(length(max = 50))]
    pub city: Option<String>,
    
    pub country: Option<CountryCode>,
    pub pronoun: Vec<Pronoun>,
    
    #[validate(range(min = 100, max = 250))]
    pub height: Option<i32>,
    
    #[validate(length(max = 500))]
    pub fun_fact: Option<serde_json::Value>,
    
    #[validate(length(max = 100))]
    pub job_title: Option<String>,
    
    #[validate(length(max = 100))]
    pub company: Option<String>,
    
    #[validate(length(max = 100))]
    pub school: Option<String>,
    
    pub education_level: Option<EducationLevel>,
    pub spoken_languages: Vec<AppSettingsLanguage>,
    
    pub interests: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateProfileRequest {
    #[validate(length(min = 2, max = 50))]
    pub full_name: Option<String>,
    
    pub birth_date: Option<chrono::NaiveDate>,
    pub gender: Option<Gender>,
    
    #[validate(length(max = 100))]
    pub bio: Option<String>,
    
    #[validate(length(max = 50))]
    pub city: Option<String>,
    
    pub country: Option<CountryCode>,
    pub pronoun: Option<Vec<Pronoun>>,
    
    #[validate(range(min = 100, max = 250))]
    pub height: Option<i32>,
    
    #[validate(length(max = 500))]
    pub fun_fact: Option<serde_json::Value>,
    
    #[validate(length(max = 100))]
    pub job_title: Option<String>,
    
    #[validate(length(max = 100))]
    pub company: Option<String>,
    
    #[validate(length(max = 100))]
    pub school: Option<String>,
    
    pub education_level: Option<EducationLevel>,
    pub spoken_languages: Option<Vec<AppSettingsLanguage>>,
    
    pub interests: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateHabitsRequest {
    pub smoking: Option<Smoking>,
    pub drinking: Option<Drinking>,
    pub drugs: Option<bool>,
    pub sports: Option<Sport>,
    pub pets: Option<Vec<Pet>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateLifestylePreferencesRequest {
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

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateAppSettingsRequest {
    pub language: Option<AppSettingsLanguage>,
    pub theme_mode: Option<AppSettingsThemeMode>,
    pub measurement_unit: Option<MeasurementUnit>,
    pub distance_unit: Option<DistanceUnit>,
    pub notifications: Option<serde_json::Value>,
    pub is_ghost_mode: Option<bool>,
    pub autoplay_videos: Option<AutoplayVideo>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateDiscoveryFiltersRequest {
    #[validate(range(min = 18, max = 100))]
    pub min_age: Option<i32>,
    
    #[validate(range(min = 18, max = 100))]
    pub max_age: Option<i32>,
    
    pub age_flexible: Option<bool>,
    
    #[validate(range(min = 1))]
    pub max_distance: Option<i32>,
    
    pub distance_flexible: Option<bool>,
    
    pub interested_in: Option<InterestedIn>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePremiumFiltersRequest {
    #[validate(range(min = 100, max = 250))]
    pub min_height: Option<i32>,
    
    #[validate(range(min = 100, max = 250))]
    pub max_height: Option<i32>,
    
    pub required_education: Option<EducationLevel>,
    pub required_verified_status: Option<bool>,
    pub required_languages: Option<Vec<AppSettingsLanguage>>,
    pub required_relationship_intent: Option<RelationshipIntent>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdatePremiumPlusFiltersRequest {
    pub required_zodiac_sign: Option<Vec<ZodiacSign>>,
    pub required_smoking_habit: Option<Vec<Smoking>>,
    pub required_drinking_habit: Option<Vec<Drinking>>,
    pub required_family_plans: Option<Vec<FamilyPlan>>,
    pub required_pets: Option<Vec<Pet>>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct AddProfileQuestionRequest {
    #[validate(length(min = 1))]
    pub question: String,
    
    #[validate(length(min = 1))]
    pub answer: String,
}
