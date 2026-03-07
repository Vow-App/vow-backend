use anyhow::Result;
use sqlx::PgPool;
use uuid::Uuid;

use crate::domain::models::{
    Profile, ProfileQuestion, Habit, LifestylePreference, AppSettings,
    DiscoveryFilter, PremiumFilter, PremiumPlusFilter
};
use crate::errors::AppError;

pub struct ProfileRepository {
    pool: PgPool,
}

impl ProfileRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // Profile methods
    pub async fn find_by_user_id(&self, user_id: Uuid) -> Result<Option<Profile>, AppError> {
        sqlx::query_as::<_, Profile>(
            r#"
            SELECT * FROM vow.profiles 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn create(&self, profile: &Profile) -> Result<Profile, AppError> {
        sqlx::query_as::<_, Profile>(
            r#"
            INSERT INTO vow.profiles (
                user_id, full_name, bio, birth_date, gender, city, country, 
                pronoun, height, fun_fact, job_title, company, school, 
                education_level, spoken_languages, interests
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16)
            RETURNING *
            "#
        )
        .bind(profile.user_id)
        .bind(&profile.full_name)
        .bind(&profile.bio)
        .bind(profile.birth_date)
        .bind(profile.gender)
        .bind(&profile.city)
        .bind(profile.country)
        .bind(&profile.pronoun)
        .bind(profile.height)
        .bind(profile.fun_fact)
        .bind(&profile.job_title)
        .bind(&profile.company)
        .bind(&profile.school)
        .bind(profile.education_level)
        .bind(&profile.spoken_languages)
        .bind(profile.interests)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn update(&self, profile: &Profile) -> Result<Profile, AppError> {
        sqlx::query_as::<_, Profile>(
            r#"
            UPDATE vow.profiles 
            SET full_name = $2, bio = $3, birth_date = $4, gender = $5, city = $6, 
                country = $7, pronoun = $8, height = $9, fun_fact = $10, 
                job_title = $11, company = $12, school = $13, education_level = $14, 
                spoken_languages = $15, interests = $16
            WHERE user_id = $1
            RETURNING *
            "#
        )
        .bind(profile.user_id)
        .bind(&profile.full_name)
        .bind(&profile.bio)
        .bind(profile.birth_date)
        .bind(profile.gender)
        .bind(&profile.city)
        .bind(profile.country)
        .bind(&profile.pronoun)
        .bind(profile.height)
        .bind(profile.fun_fact)
        .bind(&profile.job_title)
        .bind(&profile.company)
        .bind(&profile.school)
        .bind(profile.education_level)
        .bind(&profile.spoken_languages)
        .bind(profile.interests)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn search_profiles(
        &self,
        user_id: Uuid,
        min_age: i32,
        max_age: i32,
        max_distance_km: i32,
        interested_in: &str,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<Profile>, AppError> {
        sqlx::query_as::<_, Profile>(
            r#"
            SELECT p.* FROM vow.profiles p
            JOIN vow.users u ON p.user_id = u.id
            WHERE p.user_id != $1
              AND u.is_deleted = false
              AND EXTRACT(YEAR FROM AGE(p.birth_date)) BETWEEN $2 AND $3
              AND u.location IS NOT NULL
              AND ST_DWithin(
                  u.location::geography,
                  (SELECT location FROM vow.users WHERE id = $1),
                  $4 * 1000
              )
              AND p.gender = $5
            ORDER BY RANDOM()
            LIMIT $6 OFFSET $7
            "#
        )
        .bind(user_id)
        .bind(min_age)
        .bind(max_age)
        .bind(max_distance_km)
        .bind(interested_in)
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Profile Questions methods
    pub async fn create_profile_question(&self, question: &ProfileQuestion) -> Result<ProfileQuestion, AppError> {
        sqlx::query_as::<_, ProfileQuestion>(
            r#"
            INSERT INTO vow.profile_questions (user_id, created_at, content)
            VALUES ($1, $2, $3)
            RETURNING *
            "#
        )
        .bind(question.user_id)
        .bind(question.created_at)
        .bind(&question.content)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_profile_questions(&self, user_id: Uuid) -> Result<Vec<ProfileQuestion>, AppError> {
        sqlx::query_as::<_, ProfileQuestion>(
            r#"
            SELECT * FROM vow.profile_questions 
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Habits methods
    pub async fn upsert_habits(&self, habits: &Habit) -> Result<Habit, AppError> {
        sqlx::query_as::<_, Habit>(
            r#"
            INSERT INTO vow.habits (user_id, smoking, drinking, drugs, sports, pets)
            VALUES ($1, $2, $3, $4, $5)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                smoking = EXCLUDED.smoking,
                drinking = EXCLUDED.drinking,
                drugs = EXCLUDED.drugs,
                sports = EXCLUDED.sports,
                pets = EXCLUDED.pets
            RETURNING *
            "#
        )
        .bind(habits.user_id)
        .bind(habits.smoking)
        .bind(habits.drinking)
        .bind(habits.drugs)
        .bind(habits.sports)
        .bind(&habits.pets)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_habits(&self, user_id: Uuid) -> Result<Option<Habit>, AppError> {
        sqlx::query_as::<_, Habit>(
            r#"
            SELECT * FROM vow.habits 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Lifestyle Preferences methods
    pub async fn upsert_lifestyle_preferences(&self, preferences: &LifestylePreference) -> Result<LifestylePreference, AppError> {
        sqlx::query_as::<_, LifestylePreference>(
            r#"
            INSERT INTO vow.lifestyle_preferences (
                user_id, relationship_intent, relationship_type, sexual_orientation, 
                family_plan, personality_type, communication_pref, love_language, 
                video_game, zodiac_sign
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                relationship_intent = EXCLUDED.relationship_intent,
                relationship_type = EXCLUDED.relationship_type,
                sexual_orientation = EXCLUDED.sexual_orientation,
                family_plan = EXCLUDED.family_plan,
                personality_type = EXCLUDED.personality_type,
                communication_pref = EXCLUDED.communication_pref,
                love_language = EXCLUDED.love_language,
                video_game = EXCLUDED.video_game,
                zodiac_sign = EXCLUDED.zodiac_sign
            RETURNING *
            "#
        )
        .bind(preferences.user_id)
        .bind(preferences.relationship_intent)
        .bind(&preferences.relationship_type)
        .bind(&preferences.sexual_orientation)
        .bind(preferences.family_plan)
        .bind(preferences.personality_type)
        .bind(preferences.communication_pref)
        .bind(preferences.love_language)
        .bind(preferences.video_game)
        .bind(preferences.zodiac_sign)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_lifestyle_preferences(&self, user_id: Uuid) -> Result<Option<LifestylePreference>, AppError> {
        sqlx::query_as::<_, LifestylePreference>(
            r#"
            SELECT * FROM vow.lifestyle_preferences 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // App Settings methods
    pub async fn upsert_app_settings(&self, settings: &AppSettings) -> Result<AppSettings, AppError> {
        sqlx::query_as::<_, AppSettings>(
            r#"
            INSERT INTO vow.app_settings (
                user_id, language, theme_mode, measurement_unit, distance_unit, 
                notifications, is_ghost_mode, autoplay_videos
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                language = EXCLUDED.language,
                theme_mode = EXCLUDED.theme_mode,
                measurement_unit = EXCLUDED.measurement_unit,
                distance_unit = EXCLUDED.distance_unit,
                notifications = EXCLUDED.notifications,
                is_ghost_mode = EXCLUDED.is_ghost_mode,
                autoplay_videos = EXCLUDED.autoplay_videos
            RETURNING *
            "#
        )
        .bind(settings.user_id)
        .bind(settings.language)
        .bind(settings.theme_mode)
        .bind(settings.measurement_unit)
        .bind(settings.distance_unit)
        .bind(settings.notifications)
        .bind(settings.is_ghost_mode)
        .bind(settings.autoplay_videos)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_app_settings(&self, user_id: Uuid) -> Result<Option<AppSettings>, AppError> {
        sqlx::query_as::<_, AppSettings>(
            r#"
            SELECT * FROM vow.app_settings 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Discovery Filters methods
    pub async fn upsert_discovery_filters(&self, filters: &DiscoveryFilter) -> Result<DiscoveryFilter, AppError> {
        sqlx::query_as::<_, DiscoveryFilter>(
            r#"
            INSERT INTO vow.discovery_filters (
                user_id, min_age, max_age, age_flexible, max_distance, 
                distance_flexible, interested_in, updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                min_age = EXCLUDED.min_age,
                max_age = EXCLUDED.max_age,
                age_flexible = EXCLUDED.age_flexible,
                max_distance = EXCLUDED.max_distance,
                distance_flexible = EXCLUDED.distance_flexible,
                interested_in = EXCLUDED.interested_in,
                updated_at = EXCLUDED.updated_at
            RETURNING *
            "#
        )
        .bind(filters.user_id)
        .bind(filters.min_age)
        .bind(filters.max_age)
        .bind(filters.age_flexible)
        .bind(filters.max_distance)
        .bind(filters.distance_flexible)
        .bind(filters.interested_in)
        .bind(filters.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_discovery_filters(&self, user_id: Uuid) -> Result<Option<DiscoveryFilter>, AppError> {
        sqlx::query_as::<_, DiscoveryFilter>(
            r#"
            SELECT * FROM vow.discovery_filters 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Premium Filters methods
    pub async fn upsert_premium_filters(&self, filters: &PremiumFilter) -> Result<PremiumFilter, AppError> {
        sqlx::query_as::<_, PremiumFilter>(
            r#"
            INSERT INTO vow.premium_filters (
                user_id, min_height, max_height, required_education, 
                required_verified_status, required_languages, required_relationship_intent
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                min_height = EXCLUDED.min_height,
                max_height = EXCLUDED.max_height,
                required_education = EXCLUDED.required_education,
                required_verified_status = EXCLUDED.required_verified_status,
                required_languages = EXCLUDED.required_languages,
                required_relationship_intent = EXCLUDED.required_relationship_intent
            RETURNING *
            "#
        )
        .bind(filters.user_id)
        .bind(filters.min_height)
        .bind(filters.max_height)
        .bind(filters.required_education)
        .bind(filters.required_verified_status)
        .bind(&filters.required_languages)
        .bind(filters.required_relationship_intent)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_premium_filters(&self, user_id: Uuid) -> Result<Option<PremiumFilter>, AppError> {
        sqlx::query_as::<_, PremiumFilter>(
            r#"
            SELECT * FROM vow.premium_filters 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }

    // Premium Plus Filters methods
    pub async fn upsert_premium_plus_filters(&self, filters: &PremiumPlusFilter) -> Result<PremiumPlusFilter, AppError> {
        sqlx::query_as::<_, PremiumPlusFilter>(
            r#"
            INSERT INTO vow.premium_plus_filters (
                user_id, required_zodiac_sign, required_smoking_habit, 
                required_drinking_habit, required_family_plans, required_pets
            )
            VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT (user_id) 
            DO UPDATE SET 
                required_zodiac_sign = EXCLUDED.required_zodiac_sign,
                required_smoking_habit = EXCLUDED.required_smoking_habit,
                required_drinking_habit = EXCLUDED.required_drinking_habit,
                required_family_plans = EXCLUDED.required_family_plans,
                required_pets = EXCLUDED.required_pets
            RETURNING *
            "#
        )
        .bind(filters.user_id)
        .bind(&filters.required_zodiac_sign)
        .bind(&filters.required_smoking_habit)
        .bind(&filters.required_drinking_habit)
        .bind(&filters.required_family_plans)
        .bind(&filters.required_pets)
        .fetch_one(&self.pool)
        .await
        .map_err(AppError::from)
    }

    pub async fn get_premium_plus_filters(&self, user_id: Uuid) -> Result<Option<PremiumPlusFilter>, AppError> {
        sqlx::query_as::<_, PremiumPlusFilter>(
            r#"
            SELECT * FROM vow.premium_plus_filters 
            WHERE user_id = $1
            "#
        )
        .bind(user_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(AppError::from)
    }
}
