set search_path = vow, public;

create table if not exists vow.lifestyle_preferences (
  user_id uuid not null,
  relationship_intent vow.relationship_intent_enum,
  relationship_type vow.relationship_type_enum[],
  sexual_orientation vow.sexual_orientation_enum[],
  family_plan vow.family_plan_enum,
  personality_type vow.personality_type_enum,
  communication_pref vow.communication_pref_enum,
  love_language vow.love_language_enum,
  video_game vow.video_game_enum,
  zodiac_sign vow.zodiac_sign_enum,
  constraint lifestyle_preferences_pkey primary key (user_id),
  constraint lifestyle_preferences_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists lifestyle_preferences_relationship_type_gin_idx on vow.lifestyle_preferences using gin (relationship_type);
create index if not exists lifestyle_preferences_sexual_orientation_gin_idx on vow.lifestyle_preferences using gin (sexual_orientation);
create index if not exists lifestyle_preferences_zodiac_sign_idx on vow.lifestyle_preferences (zodiac_sign);
