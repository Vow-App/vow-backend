set search_path = vow, public;

create table if not exists vow.premium_plus_filters (
  user_id uuid not null,
  required_zodiac_sign vow.zodiac_sign_enum[],
  required_smoking_habit vow.smoking_enum[],
  required_drinking_habit vow.drinking_enum[],
  required_family_plans vow.family_plan_enum[],
  required_pets vow.pet_enum[],
  constraint premium_plus_filters_pkey primary key (user_id),
  constraint premium_plus_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists premium_plus_filters_required_zodiac_sign_gin_idx on vow.premium_plus_filters using gin (required_zodiac_sign);
