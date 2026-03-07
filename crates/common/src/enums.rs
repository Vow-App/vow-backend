use serde::{Deserialize, Serialize};
use sqlx::Type;

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "account_status_enum", rename_all = "lowercase")]
pub enum AccountStatus {
    Activated,
    Banned,
    Deleted,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "gender_enum", rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
    NonBinary,
    Other,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "pronoun_enum", rename_all = "lowercase")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "education_level_enum", rename_all = "snake_case")]
pub enum EducationLevel {
    HighSchool,
    Bachelor,
    Master,
    Phd,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "relationship_intent_enum", rename_all = "snake_case")]
pub enum RelationshipIntent {
    LongTerm,
    ShortTerm,
    NewFriends,
    NotSure,
    NotSerious,
    WantMarried,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "relationship_type_enum", rename_all = "lowercase")]
pub enum RelationshipType {
    Monogamous,
    Polyamorous,
    Open,
    Explore,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "sexual_orientation_enum", rename_all = "lowercase")]
pub enum SexualOrientation {
    Straight,
    Gay,
    Lesbian,
    Bisexual,
    Pansexual,
    Queer,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "communication_pref_enum", rename_all = "snake_case")]
pub enum CommunicationPref {
    Texting,
    Irl,
    VideoCalls,
    PhoneCalls,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "love_language_enum", rename_all = "snake_case")]
pub enum LoveLanguage {
    Words,
    Acts,
    Gifts,
    QualityTime,
    Touch,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "content_type_enum", rename_all = "lowercase")]
pub enum ContentType {
    Text,
    Gif,
    Audio,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "media_type_enum", rename_all = "lowercase")]
pub enum MediaType {
    Picture,
    Video,
    Gif,
    Audio,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "action_type_enum", rename_all = "lowercase")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "origin_enum", rename_all = "snake_case")]
pub enum Origin {
    SwipeDeck,
    Explore,
    TopPicks,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "subscription_tier_enum", rename_all = "lowercase")]
pub enum SubscriptionTier {
    Plus,
    Gold,
    Platinum,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "subscription_status_enum", rename_all = "snake_case")]
pub enum SubscriptionStatus {
    Activated,
    Expired,
    PastDue,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "billing_cycle_enum", rename_all = "lowercase")]
pub enum BillingCycle {
    Weekly,
    Monthly,
    Semiannually,
    Annually,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "achievement_kind_enum", rename_all = "snake_case")]
pub enum AchievementKind {
    LoginStreak,
    MessagesSent,
    MatchesMade,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "app_settings_language_enum", rename_all = "lowercase")]
pub enum AppSettingsLanguage {
    Fr,
    En,
    Sp,
    It,
    Po,
    De,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "app_settings_theme_mode_enum", rename_all = "lowercase")]
pub enum AppSettingsThemeMode {
    Light,
    Dark,
    System,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "measurement_unit_enum", rename_all = "lowercase")]
pub enum MeasurementUnit {
    Metric,
    Imperial,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "distance_unit_enum", rename_all = "lowercase")]
pub enum DistanceUnit {
    Km,
    Miles,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "autoplay_video_enum", rename_all = "lowercase")]
pub enum AutoplayVideo {
    Always,
    Wifi,
    Never,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "badge_enum", rename_all = "snake_case")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "country_code_enum", rename_all = "lowercase")]
pub enum CountryCode {
    Afg,
    Ala,
    Alb,
    Dza,
    Asm,
    And,
    Ago,
    Aia,
    Ata,
    Atg,
    Arg,
    Arm,
    Abw,
    Aus,
    Aut,
    Aze,
    Bhs,
    Bhr,
    Bgd,
    Brb,
    Blr,
    Bel,
    Blz,
    Ben,
    Bmu,
    Btn,
    Bol,
    Bes,
    Bih,
    Bwa,
    Bvt,
    Bra,
    Iot,
    Brn,
    Bgr,
    Bfa,
    Bdi,
    Khm,
    Cmr,
    Can,
    Cpv,
    Cym,
    Caf,
    Tcd,
    Chl,
    Chn,
    Cxr,
    Cck,
    Col,
    Com,
    Cog,
    Cod,
    Cok,
    Cri,
    Civ,
    Hrv,
    Cub,
    Cuw,
    Cyp,
    Cze,
    Dnk,
    Dji,
    Dma,
    Dom,
    Ecu,
    Egy,
    Slv,
    Gnq,
    Eri,
    Est,
    Eth,
    Flk,
    Fro,
    Fji,
    Fin,
    Fra,
    Guf,
    Pyf,
    Atf,
    Gab,
    Gmb,
    Geo,
    Deu,
    Gha,
    Gib,
    Grc,
    Grl,
    Grd,
    Glp,
    Gum,
    Gtm,
    Ggy,
    Gin,
    Gnb,
    Guy,
    Hti,
    Hmd,
    Vat,
    Hond,
    Hkg,
    Hun,
    Isl,
    Ind,
    Idn,
    Irn,
    Ira,
    Irl,
    Imn,
    Isl,
    Ita,
    Jam,
    Jpn,
    Jey,
    Jor,
    Kaz,
    Ken,
    Kir,
    Prk,
    Kor,
    Kwt,
    KgZ,
    Lao,
    Lva,
    Lbn,
    Lso,
    Lbr,
    Lby,
    Lie,
    Ltu,
    Lux,
    Mac,
    Mkd,
    Mdg,
    Mwi,
    Mys,
    Mdv,
    Mli,
    Mlt,
    Mhl,
    Mtq,
    Mrt,
    Mus,
    Myt,
    Mex,
    Fsm,
    Mda,
    Mco,
    Mng,
    Mne,
    Msr,
    Mar,
    Moz,
    Mmr,
    Nam,
    Nru,
    Npl,
    Nld,
    Ncl,
    Nzl,
    Nic,
    Ner,
    Nga,
    Niu,
    Nfk,
    Mnp,
    Nor,
    Omn,
    Pak,
    Plw,
    Pse,
    Pan,
    Png,
    Pry,
    Per,
    Phl,
    Pcn,
    Pol,
    Prt,
    Pri,
    Qat,
    Reu,
    Rou,
    Rus,
    Rwa,
    Blm,
    Shn,
    Kna,
    Lca,
    Maf,
    Spm,
    Vct,
    Wsm,
    Smr,
    Stp,
    Sau,
    Sen,
    Srb,
    Syc,
    Sle,
    Sgp,
    Sxm,
    Svk,
    Svn,
    Slb,
    Som,
    Zaf,
    Sgs,
    Ssd,
    Esp,
    Lka,
    Sdn,
    Sur,
    Sjm,
    Swz,
    Swe,
    Che,
    Syr,
    Twn,
    Tjk,
    Tza,
    Tha,
    Tls,
    Tgo,
    Tkl,
    Ton,
    Tto,
    Tun,
    Tur,
    Tkm,
    Tca,
    Tuv,
    Uga,
    Ukr,
    Are,
    Gbr,
    Usa,
    Umi,
    Ury,
    Uzb,
    Vut,
    Ven,
    Vnm,
    Vgb,
    Vir,
    Wlf,
    Esh,
    Yem,
    Zmb,
    Zwe,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "interested_in_enum", rename_all = "snake_case")]
pub enum InterestedIn {
    Men,
    Women,
    BeyondBinary,
    Everyone,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "smoking_enum", rename_all = "snake_case")]
pub enum Smoking {
    SocialSmoker,
    Smoker,
    NonSmoker,
    TryToStop,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "drinking_enum", rename_all = "snake_case")]
pub enum Drinking {
    Yes,
    Never,
    Rarely,
    Regularly,
    Socially,
    OnlyDuringWeekends,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "family_plan_enum", rename_all = "snake_case")]
pub enum FamilyPlan {
    WantKids,
    DontWantKids,
    Indifferent,
    HaveKids,
    HaveKidsButDontWantMore,
    HaveKidsButOpenToMore,
    DontHaveKidsButWantSome,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "sport_enum", rename_all = "lowercase")]
pub enum Sport {
    Never,
    Occasionally,
    Regularly,
    Always,
    Addict,
}

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "pet_enum", rename_all = "snake_case")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "personality_type_enum", rename_all = "lowercase")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "zodiac_sign_enum", rename_all = "lowercase")]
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

#[derive(Type, Debug, Clone, Serialize, Deserialize)]
#[sqlx(type_name = "video_game_enum", rename_all = "snake_case")]
pub enum VideoGame {
    Never,
    Rarely,
    Occasionally,
    Sometimes,
    Often,
    VeryOften,
    Daily,
}
