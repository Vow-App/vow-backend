-- WARNING: This schema is for context only and is not meant to be run.
-- Table order and constraints may not be valid for execution.
set
  search_path = vow,
  public;

begin;

-- delete all tables
drop table if exists vow.message_reactions;

drop table if exists vow.messages;

drop table if exists vow.top_picks;

drop table if exists vow.matches;

drop table if exists vow.daily_quotas;

drop table if exists vow.actions;

drop table if exists vow.media;

drop table if exists vow.habits;

drop table if exists vow.lifestyle_preferences;

drop table if exists vow.profile_questions;

drop table if exists vow.achievements;

drop table if exists vow.badges;

drop table if exists vow.blocked_contacts;

drop table if exists vow.user_wallets;

drop table if exists vow.subscriptions;

drop table if exists vow.premium_plus_filters;

drop table if exists vow.premium_filters;

drop table if exists vow.discovery_filters;

drop table if exists vow.app_settings;

drop table if exists vow.profiles;

drop table if exists vow.authentication;

drop table if exists vow.users;

-- delete all enumerations
drop type if exists vow.account_status_enum;

drop type if exists vow.gender_enum;

drop type if exists vow.pronoun_enum;

drop type if exists vow.education_level_enum;

drop type if exists vow.relationship_intent_enum;

drop type if exists vow.relationship_type_enum;

drop type if exists vow.sexual_orientation_enum;

drop type if exists vow.communication_pref_enum;

drop type if exists vow.love_language_enum;

drop type if exists vow.content_type_enum;

drop type if exists vow.media_type_enum;

drop type if exists vow.action_type_enum;

drop type if exists vow.origin_enum;

drop type if exists vow.subscription_tier_enum;

drop type if exists vow.subscription_status_enum;

drop type if exists vow.billing_cycle_enum;

drop type if exists vow.achievement_kind_enum;

drop type if exists vow.app_settings_language_enum;

drop type if exists vow.app_settings_theme_mode_enum;

drop type if exists vow.measurement_unit_enum;

drop type if exists vow.distance_unit_enum;

drop type if exists vow.autoplay_video_enum;

drop type if exists vow.badge_enum;

drop type if exists vow.country_code_enum;

drop type if exists vow.interested_in_enum;

drop type if exists vow.smoking_enum;

drop type if exists vow.drinking_enum;

drop type if exists vow.family_plan_enum;

drop type if exists vow.sport_enum;

drop type if exists vow.pet_enum;

drop type if exists vow.personality_type_enum;

drop type if exists vow.zodiac_sign_enum;

drop type if exists vow.video_game_enum;

-- create all tables
do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'account_status_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.account_status_enum AS ENUM ('activated','banned','deleted');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'gender_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.gender_enum AS ENUM ('male','female','non_binary','other');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'pronoun_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.pronoun_enum AS ENUM ('she','her','he','him','they','them','xe','xem','fae','faer','e','ey','em','eir','ze','hir','zir','zie','hers','his','theirs');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'education_level_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.education_level_enum AS ENUM ('high_school','bachelor','master','phd');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'relationship_intent_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.relationship_intent_enum AS ENUM ('long_term','short_term','new_friends','not_sure','not_serious','want_married');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'relationship_type_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.relationship_type_enum AS ENUM ('monogamous','polyamorous','open','explore');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'sexual_orientation_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.sexual_orientation_enum AS ENUM ('straight','gay','lesbian','bisexual','pansexual','queer');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'communication_pref_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.communication_pref_enum AS ENUM ('texting','irl','video_calls','phone_calls');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'love_language_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.love_language_enum AS ENUM ('words','acts','gifts','quality_time','touch');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'content_type_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.content_type_enum AS ENUM ('text','gif','audio');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'media_type_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.media_type_enum AS ENUM ('picture','video','gif','audio');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'action_type_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.action_type_enum AS ENUM ('like','pass','super_like','super_message','revert','delete','report','block');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'origin_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.origin_enum AS ENUM ('swipe_deck','explore','top_picks');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'subscription_tier_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.subscription_tier_enum AS ENUM ('plus','gold','platinum');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'subscription_status_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.subscription_status_enum AS ENUM ('activated','expired','past_due');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'billing_cycle_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.billing_cycle_enum AS ENUM ('weekly','monthly','semiannually','annually');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'achievement_kind_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.achievement_kind_enum AS ENUM ('login_streak','messages_sent','matches_made');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'app_settings_language_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.app_settings_language_enum AS ENUM ('fr','en','sp','it','po','de');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'app_settings_theme_mode_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.app_settings_theme_mode_enum AS ENUM ('light','dark','system');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'measurement_unit_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.measurement_unit_enum AS ENUM ('metric','imperial');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'distance_unit_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.distance_unit_enum AS ENUM ('km','miles');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'autoplay_video_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.autoplay_video_enum AS ENUM ('always','wifi','never');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'badge_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.badge_enum AS ENUM ('icon_bronze','icon_silver','icon_gold','top_match','new_user','verified','trending','active_member','community_helper','photo_star','conversation_starter','event_host','long_term_member','first_message','premium_subscriber');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'country_code_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.country_code_enum AS ENUM ('afg','ala','alb','dza','asm','and','ago','aia','ata','atg','arg','arm','abw','aus','aut','aze','bhs','bhr','bgd','brb','blr','bel','blz','ben','bmu','btn','bol','bes','bih','bwa','bvt','bra','iot','brn','bgr','bfa','bdi','khm','cmr','can','cpv','cym','caf','tcd','chl','chn','cxr','cck','col','com','cog','cod','cok','cri','civ','hrv','cub','cuw','cyp','cze','dnk','dji','dma','dom','ecu','egy','slv','gnq','eri','est','eth','flk','fro','fji','fin','fra','guf','pyf','atf','gab','gmb','geo','deu','gha','gib','grc','grl','grd','glp','gum','gtm','ggy','gin','gnb','guy','hti','hmd','vat','hnd','hkg','hun','isl','ind','idn','irn','irq','irl','imn','isr','ita','jam','jpn','jey','jor','kaz','ken','kir','prk','kor','kwt','kgz','lao','lva','lbn','lso','lbr','lby','lie','ltu','lux','mac','mkd','mdg','mwi','mys','mdv','mli','mlt','mhl','mtq','mrt','mus','myt','mex','fsm','mda','mco','mng','mne','msr','mar','moz','mmr','nam','nru','npl','nld','ncl','nzl','nic','ner','nga','niu','nfk','mnp','nor','omn','pak','plw','pse','pan','png','pry','per','phl','pcn','pol','prt','pri','qat','reu','rou','rus','rwa','blm','shn','kna','lca','maf','spm','vct','wsm','smr','stp','sau','sen','srb','syc','sle','sgp','sxm','svk','svn','slb','som','zaf','sgs','ssd','esp','lka','sdn','sur','sjm','swz','swe','che','syr','twn','tjk','tza','tha','tls','tgo','tkl','ton','tto','tun','tur','tkm','tca','tuv','uga','ukr','are','gbr','usa','umi','ury','uzb','vut','ven','vnm','vgb','vir','wlf','esh','yem','zmb','zwe');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'interested_in_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.interested_in_enum AS ENUM ('men','women','beyond_binary','everyone');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'smoking_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.smoking_enum AS ENUM ('social_smoker','smoker','non_smoker','try_to_stop');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'drinking_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.drinking_enum AS ENUM ('yes','never','rarely','regularly','socially','only_during_weekends');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'family_plan_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.family_plan_enum AS ENUM ('want_kids','dont_want_kids','indifferent','have_kids','have_kids_but_dont_want_more','have_kids_but_open_to_more','dont_have_kids_but_want_some');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'sport_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.sport_enum AS ENUM ('never','occasionally','regularly','always','addict');
  END IF;
END$$;

-- x
do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'pet_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.pet_enum AS ENUM ('none','other','i_want_pet','not_yet','allergic_to_pets','dog','cat','fish','bird','hamster','rabbit','turtle','snake','lizard','ferret','guinea','parrot','horse','chicken','hedgehog','tarantula','mini','goat');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'personality_type_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.personality_type_enum AS ENUM ('istj','isfj','infj','intj','istp','isfp','infp','intp','estp','esfp','enfp','entp','estj','esfj','enfj','entj');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'zodiac_sign_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.zodiac_sign_enum AS ENUM ('aries','taurus','gemini','cancer','leo','virgo','libra','scorpio','sagittarius','capricorn','aquarius','pisces');
  END IF;
END$$;

do $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_namespace n JOIN pg_type t ON t.typnamespace = n.oid WHERE t.typname = 'video_game_enum' AND n.nspname = 'vow') THEN
    CREATE TYPE vow.video_game_enum AS ENUM ('never','rarely','occasionally','sometimes','often','very_often','daily');
  END IF;
END$$;

create table vow.users (
  id uuid not null default gen_random_uuid (),
  email text unique,
  phone_number text unique,
  is_verified boolean not null default false,
  account_status account_status_enum not null default 'activated'::vow.account_status_enum,
  location geography,
  is_deleted boolean not null default false,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  constraint users_pkey primary key (id)
);

create table vow.achievements (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  kind achievement_kind_enum[] not null,
  progress integer default 0,
  goal integer default 100,
  unlocked_at timestamp with time zone not null,
  constraint achievements_pkey primary key (id),
  constraint achievements_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.actions (
  id uuid not null default gen_random_uuid (),
  actor_id uuid not null,
  target_id uuid not null,
  action_type action_type_enum not null,
  origin origin_enum not null,
  metadata jsonb,
  created_at timestamp with time zone default now(),
  constraint actions_pkey primary key (id),
  constraint actions_actor_id_fkey foreign key(actor_id) references vow.users (id) on delete cascade,
  constraint actions_target_id_fkey foreign key(target_id) references vow.users (id) on delete cascade
);

create table vow.app_settings (
  user_id uuid not null,
  language app_settings_language_enum not null,
  theme_mode app_settings_theme_mode_enum not null,
  measurement_unit measurement_unit_enum not null,
  distance_unit distance_unit_enum not null,
  notifications jsonb,
  is_ghost_mode boolean not null default false,
  autoplay_videos autoplay_video_enum not null,
  constraint app_settings_pkey primary key (user_id),
  constraint app_settings_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.authentication (
  user_id uuid not null,
  login text not null unique,
  password_hash text not null,
  created_at timestamp with time zone not null default now(),
  constraint authentication_pkey primary key (user_id),
  constraint authentication_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.badges (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  name badge_enum[] not null,
  unlocked_at timestamp with time zone not null default now(),
  constraint badges_pkey primary key (id),
  constraint badges_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.blocked_contacts (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  phone_hash text not null,
  created_at timestamp with time zone not null default now(),
  constraint blocked_contacts_pkey primary key (id),
  constraint blocked_contacts_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.daily_quotas (
  user_id uuid not null,
  swipe_count integer not null default 0,
  origin origin_enum not null default 'swipe_deck',
  last_reset timestamp with time zone default now(),
  constraint daily_quotas_pkey primary key (user_id),
  constraint daily_quotas_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.discovery_filters (
  user_id uuid not null,
  min_age integer not null default 18,
  max_age integer not null default 100,
  age_flexible boolean not null default false,
  max_distance integer not null,
  distance_flexible boolean not null default false,
  interested_in interested_in_enum not null,
  updated_at timestamp with time zone not null default now(),
  constraint discovery_filters_pkey primary key (user_id),
  constraint discovery_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.habits (
  user_id uuid not null,
  smoking smoking_enum,
  drinking drinking_enum,
  drugs boolean not null,
  sports sport_enum,
  pets pet_enum[],
  constraint habits_pkey primary key (user_id),
  constraint habits_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.lifestyle_preferences (
  user_id uuid not null,
  relationship_intent relationship_intent_enum,
  relationship_type relationship_type_enum[],
  sexual_orientation sexual_orientation_enum[],
  family_plan family_plan_enum,
  personality_type personality_type_enum,
  communication_pref communication_pref_enum,
  love_language love_language_enum,
  video_game video_game_enum,
  zodiac_sign zodiac_sign_enum,
  constraint lifestyle_preferences_pkey primary key (user_id),
  constraint lifestyle_preferences_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.matches (
  id uuid not null default gen_random_uuid (),
  user_one_id uuid not null,
  user_two_id uuid not null,
  match_score double precision not null default 0,
  is_deleted boolean not null default false,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone default now(),
  constraint matches_pkey primary key (id),
  constraint matches_user_one_id_fkey foreign key(user_one_id) references vow.users (id) on delete cascade,
  constraint matches_user_two_id_fkey foreign key(user_two_id) references vow.users (id) on delete cascade
);

create table vow.media (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  url text not null,
  type media_type_enum not null,
  is_validated boolean not null default false,
  blur_rate numeric not null,
  position integer not null,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone default now(),
  constraint media_pkey primary key (id),
  constraint media_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.messages (
  id uuid not null default gen_random_uuid (),
  match_id uuid not null,
  sender_id uuid not null,
  parent_message_id uuid,
  metadata jsonb,
  content_type content_type_enum default 'text'::vow.content_type_enum,
  body text,
  is_edited boolean not null default false,
  edit_history jsonb,
  sent_at timestamp with time zone default now(),
  delivered_at timestamp with time zone,
  read_at timestamp with time zone,
  edited_at timestamp with time zone,
  constraint messages_pkey primary key (id),
  constraint messages_match_id_fkey foreign key(match_id) references vow.matches (id) on delete cascade,
  constraint messages_sender_id_fkey foreign key(sender_id) references vow.users (id) on delete cascade,
  constraint messages_parent_message_id_fkey foreign key(parent_message_id) references vow.messages (id) on delete cascade
);

create table vow.message_reactions (
  message_id uuid not null,
  user_id uuid not null,
  emoji text not null,
  created_at timestamp with time zone not null default now(),
  constraint message_reactions_message_id_fkey foreign key(message_id) references vow.messages (id) on delete cascade,
  constraint message_reactions_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.premium_filters (
  user_id uuid not null,
  min_height integer,
  max_height integer,
  required_education education_level_enum,
  required_verified_status boolean not null,
  required_languages app_settings_language_enum[],
  required_relationship_intent relationship_intent_enum,
  constraint premium_filters_pkey primary key (user_id),
  constraint premium_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.premium_plus_filters (
  user_id uuid not null,
  required_zodiac_sign zodiac_sign_enum[],
  required_smoking_habit smoking_enum[],
  required_drinking_habit drinking_enum[],
  required_family_plans family_plan_enum[],
  required_pets pet_enum[],
  constraint premium_plus_filters_pkey primary key (user_id),
  constraint premium_plus_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.profiles (
  user_id uuid not null,
  full_name text not null,
  bio text,
  birth_date date not null check (
    birth_date is null
    or birth_date <= (CURRENT_DATE - '18 years'::interval)
  ),
  gender gender_enum not null,
  city text,
  country country_code_enum,
  pronoun pronoun_enum[],
  height integer,
  fun_fact jsonb,
  job_title text,
  company text,
  school text,
  education_level education_level_enum,
  spoken_languages app_settings_language_enum[],
  interests jsonb,
  constraint profiles_pkey primary key (user_id),
  constraint profiles_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.profile_questions (
  user_id uuid not null,
  created_at timestamp with time zone default now(),
  content jsonb not null,
  constraint profile_questions_profile_id_fkey foreign key(user_id) references vow.profiles (user_id) on delete cascade
);

create table vow.subscriptions (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  tier subscription_tier_enum not null,
  status subscription_status_enum not null,
  billing_cycle billing_cycle_enum not null,
  expires_at timestamp with time zone not null,
  created_at timestamp with time zone not null default now(),
  constraint subscriptions_pkey primary key (id),
  constraint subscriptions_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create table vow.top_picks (
  user_id uuid not null,
  suggested_user_id uuid not null,
  created_at timestamp with time zone default now(),
  constraint top_picks_pkey primary key (user_id, suggested_user_id),
  constraint top_picks_user_id_fkey foreign key(user_id) references vow.users (id),
  constraint top_picks_suggested_user_id_fkey foreign key(suggested_user_id) references vow.users (id) on delete cascade
);

create table vow.user_wallets (
  user_id uuid not null,
  super_likes_count integer not null default 0,
  super_messages_count integer not null default 0,
  boosts_count integer not null default 0,
  reverts_count integer not null default 0,
  constraint user_wallets_pkey primary key (user_id),
  constraint user_wallets_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

commit;
