use async_graphql::Enum;

use crate::domain::{
    ActionType, BillingCycle, ContentType, EducationLevel, Gender, MediaType, Origin,
    SubscriptionStatus, SubscriptionTier,
};

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum GenderGql {
    Male,
    Female,
    NonBinary,
    Other,
}

impl From<Gender> for GenderGql {
    fn from(value: Gender) -> Self {
        match value {
            Gender::Male => GenderGql::Male,
            Gender::Female => GenderGql::Female,
            Gender::NonBinary => GenderGql::NonBinary,
            Gender::Other => GenderGql::Other,
        }
    }
}

impl From<GenderGql> for Gender {
    fn from(value: GenderGql) -> Self {
        match value {
            GenderGql::Male => Gender::Male,
            GenderGql::Female => Gender::Female,
            GenderGql::NonBinary => Gender::NonBinary,
            GenderGql::Other => Gender::Other,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum EducationLevelGql {
    HighSchool,
    Bachelor,
    Master,
    Phd,
}

impl From<EducationLevel> for EducationLevelGql {
    fn from(value: EducationLevel) -> Self {
        match value {
            EducationLevel::HighSchool => EducationLevelGql::HighSchool,
            EducationLevel::Bachelor => EducationLevelGql::Bachelor,
            EducationLevel::Master => EducationLevelGql::Master,
            EducationLevel::Phd => EducationLevelGql::Phd,
        }
    }
}

impl From<EducationLevelGql> for EducationLevel {
    fn from(value: EducationLevelGql) -> Self {
        match value {
            EducationLevelGql::HighSchool => EducationLevel::HighSchool,
            EducationLevelGql::Bachelor => EducationLevel::Bachelor,
            EducationLevelGql::Master => EducationLevel::Master,
            EducationLevelGql::Phd => EducationLevel::Phd,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum ContentTypeGql {
    Text,
    Gif,
    Audio,
}

impl From<ContentType> for ContentTypeGql {
    fn from(value: ContentType) -> Self {
        match value {
            ContentType::Text => ContentTypeGql::Text,
            ContentType::Gif => ContentTypeGql::Gif,
            ContentType::Audio => ContentTypeGql::Audio,
        }
    }
}

impl From<ContentTypeGql> for ContentType {
    fn from(value: ContentTypeGql) -> Self {
        match value {
            ContentTypeGql::Text => ContentType::Text,
            ContentTypeGql::Gif => ContentType::Gif,
            ContentTypeGql::Audio => ContentType::Audio,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum MediaTypeGql {
    Picture,
    Video,
    Gif,
    Audio,
}

impl From<MediaType> for MediaTypeGql {
    fn from(value: MediaType) -> Self {
        match value {
            MediaType::Picture => MediaTypeGql::Picture,
            MediaType::Video => MediaTypeGql::Video,
            MediaType::Gif => MediaTypeGql::Gif,
            MediaType::Audio => MediaTypeGql::Audio,
        }
    }
}

impl From<MediaTypeGql> for MediaType {
    fn from(value: MediaTypeGql) -> Self {
        match value {
            MediaTypeGql::Picture => MediaType::Picture,
            MediaTypeGql::Video => MediaType::Video,
            MediaTypeGql::Gif => MediaType::Gif,
            MediaTypeGql::Audio => MediaType::Audio,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum ActionTypeGql {
    Like,
    Pass,
    SuperLike,
    SuperMessage,
    Revert,
    Delete,
    Report,
    Block,
}

impl From<ActionTypeGql> for ActionType {
    fn from(value: ActionTypeGql) -> Self {
        match value {
            ActionTypeGql::Like => ActionType::Like,
            ActionTypeGql::Pass => ActionType::Pass,
            ActionTypeGql::SuperLike => ActionType::SuperLike,
            ActionTypeGql::SuperMessage => ActionType::SuperMessage,
            ActionTypeGql::Revert => ActionType::Revert,
            ActionTypeGql::Delete => ActionType::Delete,
            ActionTypeGql::Report => ActionType::Report,
            ActionTypeGql::Block => ActionType::Block,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum ActionOriginGql {
    SwipeDeck,
    Explore,
    TopPicks,
}

impl From<ActionOriginGql> for Origin {
    fn from(value: ActionOriginGql) -> Self {
        match value {
            ActionOriginGql::SwipeDeck => Origin::SwipeDeck,
            ActionOriginGql::Explore => Origin::Explore,
            ActionOriginGql::TopPicks => Origin::TopPicks,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum SubscriptionTierGql {
    Plus,
    Gold,
    Platinum,
}

impl From<SubscriptionTier> for SubscriptionTierGql {
    fn from(value: SubscriptionTier) -> Self {
        match value {
            SubscriptionTier::Plus => SubscriptionTierGql::Plus,
            SubscriptionTier::Gold => SubscriptionTierGql::Gold,
            SubscriptionTier::Platinum => SubscriptionTierGql::Platinum,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum SubscriptionStatusGql {
    Activated,
    Expired,
    PastDue,
}

impl From<SubscriptionStatus> for SubscriptionStatusGql {
    fn from(value: SubscriptionStatus) -> Self {
        match value {
            SubscriptionStatus::Activated => SubscriptionStatusGql::Activated,
            SubscriptionStatus::Expired => SubscriptionStatusGql::Expired,
            SubscriptionStatus::PastDue => SubscriptionStatusGql::PastDue,
        }
    }
}

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(rename_items = "snake_case")]
pub enum BillingCycleGql {
    Weekly,
    Monthly,
    Semiannually,
    Annually,
}

impl From<BillingCycle> for BillingCycleGql {
    fn from(value: BillingCycle) -> Self {
        match value {
            BillingCycle::Weekly => BillingCycleGql::Weekly,
            BillingCycle::Monthly => BillingCycleGql::Monthly,
            BillingCycle::Semiannually => BillingCycleGql::Semiannually,
            BillingCycle::Annually => BillingCycleGql::Annually,
        }
    }
}
