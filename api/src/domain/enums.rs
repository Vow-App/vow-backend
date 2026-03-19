//! Postgres enums from create-data.sql (vow schema). Exact label casing.

use serde::{Deserialize, Serialize};
use sqlx::decode::Decode;
use sqlx::encode::{Encode, IsNull};
use sqlx::postgres::{PgArgumentBuffer, PgTypeInfo, PgValueRef, Postgres};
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
#[sqlx(type_name = "gender_enum", rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
    #[sqlx(rename = "non_binary")]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl ActionType {
    fn to_db_str(self) -> &'static str {
        match self {
            ActionType::Like => "like",
            ActionType::Pass => "pass",
            ActionType::SuperLike => "super_like",
            ActionType::SuperMessage => "super_message",
            ActionType::Revert => "revert",
            ActionType::Delete => "delete",
            ActionType::Report => "report",
            ActionType::Block => "block",
        }
    }
    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "like" => ActionType::Like,
            "pass" => ActionType::Pass,
            "super_like" => ActionType::SuperLike,
            "super_message" => ActionType::SuperMessage,
            "revert" => ActionType::Revert,
            "delete" => ActionType::Delete,
            "report" => ActionType::Report,
            "block" => ActionType::Block,
            _ => return Err(format!("unknown action_type: {}", s).into()),
        })
    }
}

/// DB enum uses snake_case ('swipe_deck', 'top_picks').
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    SwipeDeck,
    Explore,
    TopPicks,
}

impl Origin {
    fn to_db_str(self) -> &'static str {
        match self {
            Origin::SwipeDeck => "swipe_deck",
            Origin::Explore => "explore",
            Origin::TopPicks => "top_picks",
        }
    }
    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "swipe_deck" => Origin::SwipeDeck,
            "explore" => Origin::Explore,
            "top_picks" => Origin::TopPicks,
            _ => return Err(format!("unknown origin: {}", s).into()),
        })
    }
}

// Accept both qualified and unqualified type names so decode works when Postgres
// reports e.g. "action_type_enum" instead of "vow.action_type_enum".
impl Type<Postgres> for ActionType {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.action_type_enum")
    }
    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("action_type_enum")
    }
}

impl Type<Postgres> for Origin {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.origin_enum")
    }
    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("origin_enum")
    }
}

impl<'r> Decode<'r, Postgres> for ActionType {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for ActionType {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
}

impl<'r> Decode<'r, Postgres> for Origin {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for Origin {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubscriptionTier {
    Plus,
    Gold,
    Platinum,
}

impl SubscriptionTier {
    fn to_db_str(self) -> &'static str {
        match self {
            SubscriptionTier::Plus => "plus",
            SubscriptionTier::Gold => "gold",
            SubscriptionTier::Platinum => "platinum",
        }
    }
    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "plus" => SubscriptionTier::Plus,
            "gold" => SubscriptionTier::Gold,
            "platinum" => SubscriptionTier::Platinum,
            _ => return Err(format!("unknown subscription_tier: {}", s).into()),
        })
    }
}

impl Type<Postgres> for SubscriptionTier {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.subscription_tier_enum")
    }
    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("subscription_tier_enum")
    }
}

impl<'r> Decode<'r, Postgres> for SubscriptionTier {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for SubscriptionTier {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubscriptionStatus {
    Activated,
    Expired,
    PastDue,
}

impl SubscriptionStatus {
    fn to_db_str(self) -> &'static str {
        match self {
            SubscriptionStatus::Activated => "activated",
            SubscriptionStatus::Expired => "expired",
            SubscriptionStatus::PastDue => "past_due",
        }
    }
    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "activated" => SubscriptionStatus::Activated,
            "expired" => SubscriptionStatus::Expired,
            "past_due" => SubscriptionStatus::PastDue,
            _ => return Err(format!("unknown subscription_status: {}", s).into()),
        })
    }
}

impl Type<Postgres> for SubscriptionStatus {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.subscription_status_enum")
    }
    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("subscription_status_enum")
    }
}

impl<'r> Decode<'r, Postgres> for SubscriptionStatus {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for SubscriptionStatus {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillingCycle {
    Weekly,
    Monthly,
    Semiannually,
    Annually,
}

impl BillingCycle {
    fn to_db_str(self) -> &'static str {
        match self {
            BillingCycle::Weekly => "weekly",
            BillingCycle::Monthly => "monthly",
            BillingCycle::Semiannually => "semiannually",
            BillingCycle::Annually => "annually",
        }
    }
    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "weekly" => BillingCycle::Weekly,
            "monthly" => BillingCycle::Monthly,
            "semiannually" => BillingCycle::Semiannually,
            "annually" => BillingCycle::Annually,
            _ => return Err(format!("unknown billing_cycle: {}", s).into()),
        })
    }
}

impl Type<Postgres> for BillingCycle {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.billing_cycle_enum")
    }
    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("billing_cycle_enum")
    }
}

impl<'r> Decode<'r, Postgres> for BillingCycle {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for BillingCycle {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InterestedIn {
    Men,
    Women,
    BeyondBinary,
    Everyone,
}

impl InterestedIn {
    fn to_db_str(self) -> &'static str {
        match self {
            InterestedIn::Men => "men",
            InterestedIn::Women => "women",
            InterestedIn::BeyondBinary => "beyond_binary",
            InterestedIn::Everyone => "everyone",
        }
    }

    fn from_db_str(s: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(match s {
            "men" => InterestedIn::Men,
            "women" => InterestedIn::Women,
            "beyond_binary" => InterestedIn::BeyondBinary,
            "everyone" => InterestedIn::Everyone,
            _ => return Err(format!("unknown interested_in: {}", s).into()),
        })
    }
}

// Accept both qualified and unqualified Postgres enum type names.
//
// Some environments expose the type as `interested_in_enum` (no schema),
// others as `vow.interested_in_enum`. SQLx uses `type_name()` during
// parameter binding, so we need compatibility for both.
impl Type<Postgres> for InterestedIn {
    fn type_info() -> PgTypeInfo {
        PgTypeInfo::with_name("vow.interested_in_enum")
    }

    fn compatible(ty: &PgTypeInfo) -> bool {
        *ty == Self::type_info() || *ty == PgTypeInfo::with_name("interested_in_enum")
    }
}

impl<'r> Decode<'r, Postgres> for InterestedIn {
    fn decode(value: PgValueRef<'r>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let s = <&str as Decode<'r, Postgres>>::decode(value)?;
        Self::from_db_str(s)
    }
}

impl<'q> Encode<'q, Postgres> for InterestedIn {
    fn encode_by_ref(&self, buf: &mut PgArgumentBuffer) -> IsNull {
        <&str as Encode<'_, Postgres>>::encode_by_ref(&self.to_db_str(), buf)
    }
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
