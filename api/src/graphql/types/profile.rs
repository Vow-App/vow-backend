//! GraphQL Profile type — every column from vow.profiles.

use async_graphql::*;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::Profile as DomainProfile;

#[derive(SimpleObject)]
pub struct Profile {
    pub user_id: Uuid,
    pub full_name: String,
    pub bio: Option<String>,
    pub birth_date: NaiveDate,
    pub gender: String, // GraphQL string for gender_enum
    pub city: Option<String>,
    pub country: Option<String>,
    pub pronoun: Option<Vec<String>>,
    pub height: Option<i32>,
    /// JSON as string for GraphQL compatibility
    pub fun_fact: Option<String>,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub school: Option<String>,
    pub education_level: Option<String>,
    pub spoken_languages: Option<Vec<String>>,
    /// JSON as string
    pub interests: Option<String>,
}

impl From<DomainProfile> for Profile {
    fn from(p: DomainProfile) -> Self {
        Profile {
            user_id: p.user_id,
            full_name: p.full_name,
            bio: p.bio,
            birth_date: p.birth_date,
            gender: format!("{:?}", p.gender).to_lowercase().replace('_', " "),
            city: p.city,
            country: p.country,
            pronoun: p.pronoun,
            height: p.height,
            fun_fact: p.fun_fact.and_then(|v| serde_json::to_string(&v).ok()),
            job_title: p.job_title,
            company: p.company,
            school: p.school,
            education_level: p.education_level.map(|e| format!("{:?}", e).to_lowercase()),
            spoken_languages: p.spoken_languages,
            interests: p.interests.and_then(|v| serde_json::to_string(&v).ok()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{EducationLevel, Gender};
    use chrono::NaiveDate;

    #[test]
    fn from_domain_profile() {
        let user_id = Uuid::new_v4();
        let p = DomainProfile {
            user_id,
            full_name: "Bob".to_string(),
            bio: Some("Hello".to_string()),
            birth_date: NaiveDate::from_ymd_opt(1985, 6, 15).unwrap(),
            gender: Gender::Male,
            city: Some("Lyon".to_string()),
            country: Some("FR".to_string()),
            pronoun: None,
            height: Some(180),
            fun_fact: None,
            job_title: Some("Engineer".to_string()),
            company: None,
            school: None,
            education_level: Some(EducationLevel::Master),
            spoken_languages: Some(vec!["fr".to_string()]),
            interests: None,
        };
        let gql: Profile = p.into();
        assert_eq!(gql.user_id, user_id);
        assert_eq!(gql.full_name, "Bob");
        assert_eq!(gql.gender, "male");
        assert_eq!(gql.education_level.as_deref(), Some("master"));
    }
}
