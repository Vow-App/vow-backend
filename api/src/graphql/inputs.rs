//! GraphQL input types for mutations.

use async_graphql::*;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::graphql::types::{ContentTypeGql, EducationLevelGql, GenderGql, MediaTypeGql};

#[derive(InputObject)]
pub struct ProfileInput {
    pub full_name: String,
    pub bio: Option<String>,
    pub birth_date: NaiveDate,
    pub gender: GenderGql,
    pub city: Option<String>,
    pub country: Option<String>,
    pub height: Option<i32>,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub school: Option<String>,
    pub education_level: Option<EducationLevelGql>,
}

#[derive(InputObject)]
pub struct SendMessageInput {
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub content_type: Option<ContentTypeGql>,
    pub body: Option<String>,
}

#[derive(InputObject)]
pub struct EditMessageInput {
    pub message_id: Uuid,
    pub sender_id: Uuid,
    pub new_body: String,
}

#[derive(InputObject)]
pub struct AddReactionInput {
    pub message_id: Uuid,
    pub user_id: Uuid,
    pub emoji: String,
}

#[derive(InputObject)]
pub struct AddMediaInput {
    pub user_id: Uuid,
    pub url: String,
    pub media_type: MediaTypeGql,
    pub blur_rate: Option<f64>,
    pub position: Option<i32>,
}

#[derive(InputObject)]
pub struct CreateMatchInput {
    pub user_one_id: Uuid,
    pub user_two_id: Uuid,
    pub match_score: Option<f64>,
}

impl ProfileInput {
    pub fn to_domain_profile(self, user_id: Uuid) -> Result<crate::domain::Profile, String> {
        let gender = self.gender.into();
        let education_level = self.education_level.map(Into::into);
        Ok(crate::domain::Profile {
            user_id,
            full_name: self.full_name,
            bio: self.bio,
            birth_date: self.birth_date,
            gender,
            city: self.city,
            country: self.country,
            pronoun: None,
            height: self.height,
            fun_fact: None,
            job_title: self.job_title,
            company: self.company,
            school: self.school,
            education_level,
            spoken_languages: None,
            interests: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{EducationLevel, Gender};
    use chrono::NaiveDate;

    #[test]
    fn profile_input_to_domain_ok() {
        let user_id = Uuid::new_v4();
        let input = ProfileInput {
            full_name: "Alice".to_string(),
            bio: Some("Hi".to_string()),
            birth_date: NaiveDate::from_ymd_opt(1990, 1, 1).unwrap(),
            gender: GenderGql::Female,
            city: Some("Paris".to_string()),
            country: Some("FR".to_string()),
            height: Some(165),
            job_title: Some("Dev".to_string()),
            company: None,
            school: None,
            education_level: Some(EducationLevelGql::Bachelor),
        };
        let profile = input.to_domain_profile(user_id).unwrap();
        assert_eq!(profile.full_name, "Alice");
        assert_eq!(profile.gender, Gender::Female);
        assert_eq!(profile.education_level, Some(EducationLevel::Bachelor));
        assert_eq!(profile.user_id, user_id);
    }
}
