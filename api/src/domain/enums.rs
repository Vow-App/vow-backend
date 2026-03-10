//! Postgres enums from create-data.sql (vow schema). Exact label casing.

use serde::{Deserialize, Serialize};
use sqlx::Type;

/// PostgreSQL peut renvoyer le type comme "account_status_enum" (sans schéma).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "account_status_enum", rename_all = "lowercase")]
pub enum AccountStatus {
    Activated,
    Banned,
    Deleted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.gender_enum", rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
    NonBinary,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.pronoun_enum", rename_all = "lowercase")]
pub enum Pronoun {
    She,
    Her,
    He,
    Him,
    They,
    Them,
    Xe,
    Xem,
    Fae,
    Faer,
    E,
    Ey,
    Em,
    Eir,
    Ze,
    Hir,
    Zir,
    Zie,
    Hers,
    His,
    Theirs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.education_level_enum", rename_all = "lowercase")]
pub enum EducationLevel {
    HighSchool,
    Bachelor,
    Master,
    Phd,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.relationship_intent_enum", rename_all = "lowercase")]
pub enum RelationshipIntent {
    LongTerm,
    ShortTerm,
    NewFriends,
    NotSure,
    NotSerious,
    WantMarried,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.relationship_type_enum", rename_all = "lowercase")]
pub enum RelationshipType {
    Monogamous,
    Polyamorous,
    Open,
    Explore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.sexual_orientation_enum", rename_all = "lowercase")]
pub enum SexualOrientation {
    Straight,
    Gay,
    Lesbian,
    Bisexual,
    Pansexual,
    Queer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.communication_pref_enum", rename_all = "lowercase")]
pub enum CommunicationPref {
    Texting,
    Irl,
    VideoCalls,
    PhoneCalls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.love_language_enum", rename_all = "lowercase")]
pub enum LoveLanguage {
    Words,
    Acts,
    Gifts,
    QualityTime,
    Touch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.content_type_enum", rename_all = "lowercase")]
pub enum ContentType {
    Text,
    Gif,
    Audio,
}

/// PostgreSQL type: vow.media_type_enum (result set may report as "media_type_enum" without schema).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "media_type_enum", rename_all = "lowercase")]
pub enum MediaType {
    Picture,
    Video,
    Gif,
    Audio,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.action_type_enum", rename_all = "lowercase")]
pub enum ActionType {
    Like,
    Pass,
    SuperLike,
    SuperMessage,
    Revert,
    Delete,
    Report,
    Block,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.origin_enum", rename_all = "lowercase")]
pub enum Origin {
    SwipeDeck,
    Explore,
    TopPicks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.subscription_tier_enum", rename_all = "lowercase")]
pub enum SubscriptionTier {
    Plus,
    Gold,
    Platinum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.subscription_status_enum", rename_all = "lowercase")]
pub enum SubscriptionStatus {
    Activated,
    Expired,
    PastDue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.billing_cycle_enum", rename_all = "lowercase")]
pub enum BillingCycle {
    Weekly,
    Monthly,
    Semiannually,
    Annually,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.achievement_kind_enum", rename_all = "lowercase")]
pub enum AchievementKind {
    LoginStreak,
    MessagesSent,
    MatchesMade,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.app_settings_language_enum", rename_all = "lowercase")]
pub enum AppSettingsLanguage {
    Fr,
    En,
    Sp,
    It,
    Po,
    De,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(
    type_name = "vow.app_settings_theme_mode_enum",
    rename_all = "lowercase"
)]
pub enum AppSettingsThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.measurement_unit_enum", rename_all = "lowercase")]
pub enum MeasurementUnit {
    Metric,
    Imperial,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.distance_unit_enum", rename_all = "lowercase")]
pub enum DistanceUnit {
    Km,
    Miles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.autoplay_video_enum", rename_all = "lowercase")]
pub enum AutoplayVideo {
    Always,
    Wifi,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.badge_enum", rename_all = "lowercase")]
pub enum Badge {
    IconBronze,
    IconSilver,
    IconGold,
    TopMatch,
    NewUser,
    Verified,
    Trending,
    ActiveMember,
    CommunityHelper,
    PhotoStar,
    ConversationStarter,
    EventHost,
    LongTermMember,
    FirstMessage,
    PremiumSubscriber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.interested_in_enum", rename_all = "lowercase")]
pub enum InterestedIn {
    Men,
    Women,
    BeyondBinary,
    Everyone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.smoking_enum", rename_all = "lowercase")]
pub enum Smoking {
    SocialSmoker,
    Smoker,
    NonSmoker,
    TryToStop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.drinking_enum", rename_all = "lowercase")]
pub enum Drinking {
    Yes,
    Never,
    Rarely,
    Regularly,
    Socially,
    OnlyDuringWeekends,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.family_plan_enum", rename_all = "lowercase")]
pub enum FamilyPlan {
    WantKids,
    DontWantKids,
    Indifferent,
    HaveKids,
    HaveKidsButDontWantMore,
    HaveKidsButOpenToMore,
    DontHaveKidsButWantSome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.sport_enum", rename_all = "lowercase")]
pub enum Sport {
    Never,
    Occasionally,
    Regularly,
    Always,
    Addict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.pet_enum", rename_all = "lowercase")]
pub enum Pet {
    None,
    Other,
    IWantPet,
    NotYet,
    AllergicToPets,
    Dog,
    Cat,
    Fish,
    Bird,
    Hamster,
    Rabbit,
    Turtle,
    Snake,
    Lizard,
    Ferret,
    Guinea,
    Parrot,
    Horse,
    Chicken,
    Hedgehog,
    Tarantula,
    Mini,
    Goat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.personality_type_enum", rename_all = "lowercase")]
pub enum PersonalityType {
    Istj,
    Isfj,
    Infj,
    Intj,
    Istp,
    Isfp,
    Infp,
    Intp,
    Estp,
    Esfp,
    Enfp,
    Entp,
    Estj,
    Esfj,
    Enfj,
    Entj,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.zodiac_sign_enum", rename_all = "lowercase")]
pub enum ZodiacSign {
    Aries,
    Taurus,
    Gemini,
    Cancer,
    Leo,
    Virgo,
    Libra,
    Scorpio,
    Sagittarius,
    Capricorn,
    Aquarius,
    Pisces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[sqlx(type_name = "vow.video_game_enum", rename_all = "lowercase")]
pub enum VideoGame {
    Never,
    Rarely,
    Occasionally,
    Sometimes,
    Often,
    VeryOften,
    Daily,
}

// country_code_enum: ISO 3166-1 alpha-3. Mapped as String in Rust (too many variants).
