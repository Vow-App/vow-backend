set search_path = vow, public;

create table if not exists vow.premium_filters (
  user_id uuid not null,
  min_height integer,
  max_height integer,
  required_education vow.education_level_enum,
  required_verified_status boolean not null,
  required_languages vow.app_settings_language_enum[],
  required_relationship_intent vow.relationship_intent_enum,
  constraint premium_filters_pkey primary key (user_id),
  constraint premium_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists premium_filters_required_languages_gin_idx on vow.premium_filters using gin (required_languages);
