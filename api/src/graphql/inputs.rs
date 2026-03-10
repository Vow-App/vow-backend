//! GraphQL input types for mutations.

use async_graphql::*;
use chrono::NaiveDate;
use uuid::Uuid;

use crate::domain::{ContentType, EducationLevel, Gender, MediaType};

#[derive(InputObject)]
pub struct ProfileInput {
    pub full_name: String,
    pub bio: Option<String>,
    pub birth_date: NaiveDate,
    pub gender: String,
    pub city: Option<String>,
    pub country: Option<String>,
    pub height: Option<i32>,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub school: Option<String>,
    pub education_level: Option<String>,
}

#[derive(InputObject)]
pub struct SendMessageInput {
    pub match_id: Uuid,
    pub sender_id: Uuid,
    pub parent_message_id: Option<Uuid>,
    pub content_type: Option<String>,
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
    pub media_type: String,
    pub blur_rate: Option<f64>,
    pub position: Option<i32>,
}

#[derive(InputObject)]
pub struct CreateMatchInput {
    pub user_one_id: Uuid,
    pub user_two_id: Uuid,
    pub match_score: Option<f64>,
}

pub(crate) fn parse_gender(s: &str) -> Option<Gender> {
    match s.to_lowercase().as_str() {
        "male" => Some(Gender::Male),
        "female" => Some(Gender::Female),
        "non_binary" | "nonbinary" => Some(Gender::NonBinary),
        "other" => Some(Gender::Other),
        _ => None,
    }
}

pub(crate) fn parse_education_level(s: &str) -> Option<EducationLevel> {
    match s.to_lowercase().as_str() {
        "high_school" => Some(EducationLevel::HighSchool),
        "bachelor" => Some(EducationLevel::Bachelor),
        "master" => Some(EducationLevel::Master),
        "phd" => Some(EducationLevel::Phd),
        _ => None,
    }
}

pub(crate) fn parse_content_type(s: &str) -> Option<ContentType> {
    match s.to_lowercase().as_str() {
        "text" => Some(ContentType::Text),
        "gif" => Some(ContentType::Gif),
        "audio" => Some(ContentType::Audio),
        _ => None,
    }
}

pub(crate) fn parse_media_type(s: &str) -> Option<MediaType> {
    match s.to_lowercase().as_str() {
        "picture" => Some(MediaType::Picture),
        "video" => Some(MediaType::Video),
        "gif" => Some(MediaType::Gif),
        "audio" => Some(MediaType::Audio),
        _ => None,
    }
}

impl ProfileInput {
    pub fn to_domain_profile(self, user_id: Uuid) -> Result<crate::domain::Profile, String> {
        let gender =
            parse_gender(&self.gender).ok_or_else(|| format!("invalid gender: {}", self.gender))?;
        let education_level = self
            .education_level
            .as_ref()
            .and_then(|s| parse_education_level(s));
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
