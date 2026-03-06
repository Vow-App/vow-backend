set search_path = vow, public;

create table if not exists vow.profiles (
  user_id uuid not null,
  full_name text not null,
  bio text,
  birth_date date not null,
  gender vow.gender_enum not null,
  city text,
  country vow.country_code_enum,
  pronoun vow.pronoun_enum[],
  height integer,
  fun_fact jsonb,
  job_title text,
  company text,
  school text,
  education_level vow.education_level_enum,
  spoken_languages vow.app_settings_language_enum[],
  interests jsonb,
  constraint profiles_pkey primary key (user_id),
  constraint profiles_birth_date_check check (
    birth_date is null
    or birth_date <= (current_date - '18 years'::interval)
  ),
  constraint profiles_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists profiles_gender_idx on vow.profiles (gender);
create index if not exists profiles_country_idx on vow.profiles (country);
create index if not exists profiles_education_level_idx on vow.profiles (education_level);
create index if not exists profiles_spoken_languages_gin_idx on vow.profiles using gin (spoken_languages);
create index if not exists profiles_interests_gin_idx on vow.profiles using gin (interests);
