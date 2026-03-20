-- insert-data.sql
-- Jeu de données pour le schéma vow
-- Exécutez ce fichier dans votre base Supabase (psql ou SQL editor)
-- Hypothèse : ~1000 utilisateurs
set
  search_path = vow,
  public;

begin;

-- 0) CLEANUP: delete all tables
delete from vow.message_reactions;

delete from vow.messages;

delete from vow.top_picks;

delete from vow.matches;

delete from vow.daily_quotas;

delete from vow.actions;

delete from vow.media;

delete from vow.lifestyle_preferences;

delete from vow.profile_questions;

delete from vow.achievements;

delete from vow.badges;

delete from vow.blocked_contacts;

delete from vow.user_wallets;

delete from vow.subscriptions;

delete from vow.premium_plus_filters;

delete from vow.premium_filters;

delete from vow.discovery_filters;

delete from vow.app_settings;

delete from vow.profiles;

delete from vow.authentication;

delete from vow.users;

-- 1) Insert users
with
  gen as (
    select
      generate_series as n,
      gen_random_uuid () as uid
    from
      generate_series(1, 1000)
  )
insert into
  vow.users (id, email, created_at)
select
  uid,
  'user' || n || '@gmail.com',
  now() - (random() * interval '365 days')
from
  gen
on conflict (id) do nothing;

-- 2) Insert authentication using same generated UUIDs from users that were just inserted
-- Fonction utilitaire : hacher le préfixe de l'email avec MD5
create or replace function hash_password_from_email (email_text text) RETURNS text LANGUAGE sql STABLE as $$
SELECT md5(split_part(email_text, '@', 1) || 'vow_salt_2024');
$$;

insert into
  vow.authentication (user_id, login, password_hash, created_at)
select
  u.id,
  u.email,
  hash_password_from_email (u.email),
  u.created_at
from
  vow.users u
where
  u.email like 'user%'
order by
  u.created_at desc
limit
  1000
on conflict (user_id) do nothing;

-- 3) Insère un profile par utilisateur dont l'email commence par 'user'
with
  user_pool as (
    select
      id,
      email
    from
      vow.users
    where
      email like 'user%'
    limit
      1000
  ),
  rand_pronouns as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as p
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.pronoun_enum)) k (v)
    group by
      u.id
  ),
  rand_langs as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as l
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.app_settings_language_enum)) k (v)
    group by
      u.id
  )
insert into
  vow.profiles (
    user_id,
    full_name,
    bio,
    birth_date,
    gender,
    city,
    country,
    pronoun,
    height,
    fun_fact,
    job_title,
    company,
    school,
    education_level,
    spoken_languages,
    interests
  )
select
  u.id,
  initcap(
    substring(
      u.email
      from
        1 for position('@' in u.email) -1
    )
  ) as full_name,
  'Hello, I am ' || substring(
    u.email
    from
      1 for position('@' in u.email) -1
  ) || '.' as bio,
  (
    date_trunc('day', now()) - ((18 + floor(random() * 83)) || ' years')::interval
  )::date as birth_date,
  (
    array[
      'male'::vow.gender_enum,
      'female'::vow.gender_enum,
      'non_binary'::vow.gender_enum,
      'other'::vow.gender_enum
    ]
  ) [floor(random() * 4 + 1)],
  (
    array[
      'Paris',
      'Lyon',
      'Marseille',
      'Toulouse',
      'Nice',
      'Nantes',
      'Strasbourg',
      'Bordeaux',
      'Lille'
    ]
  ) [floor(random() * 9 + 1)],
  (
    array[
      'fra'::vow.country_code_enum,
      'usa'::vow.country_code_enum,
      'esp'::vow.country_code_enum,
      'deu'::vow.country_code_enum,
      'ita'::vow.country_code_enum,
      'gbr'::vow.country_code_enum,
      'can'::vow.country_code_enum
    ]
  ) [floor(random() * 7 + 1)],
  -- Sélection aléatoire des pronoms
  (rp.p) [1:floor(random() * 21 + 1)],
  150 + floor(random() * 50)::int,
  jsonb_build_object('note', 'Auto-generated profile') as fun_fact,
  (
    array[
      'Developer',
      'Designer',
      'Manager',
      'Teacher',
      'Doctor',
      'Artist',
      'Engineer',
      'Consultant'
    ]
  ) [floor(random() * 8 + 1)],
  (
    array[
      'TechCorp',
      'DesignStudio',
      'HealthPlus',
      'EduFirst',
      'CreativeAgency',
      'DataTech',
      'GreenEnergy'
    ]
  ) [floor(random() * 7 + 1)],
  (
    array[
      'MIT',
      'Stanford',
      'Harvard',
      'Sorbonne',
      'Oxford',
      'ETH',
      'TU Munich'
    ]
  ) [floor(random() * 7 + 1)],
  (
    array[
      'high_school'::vow.education_level_enum,
      'bachelor'::vow.education_level_enum,
      'master'::vow.education_level_enum,
      'phd'::vow.education_level_enum
    ]
  ) [floor(random() * 4 + 1)],
  -- Sélection des langues
  rl.l[1:floor(random() * 6 + 1)],
  jsonb_build_object(
    'hobbies',
    jsonb_build_array(
      (
        array[
          'Reading',
          'Traveling',
          'Cooking',
          'Sports',
          'Music',
          'Gaming',
          'Photography',
          'Art'
        ]
      ) [floor(random() * 8 + 1)]
    )
  )
from
  user_pool u
  join rand_pronouns rp on u.id = rp.id
  join rand_langs rl on u.id = rl.id
on conflict (user_id) do nothing;

-- 4) lifestyle_preferences (avec casts d'enum)
with
  user_pool as (
    select
      id
    from
      vow.users
    limit
      1000
  ),
  rand_rel as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as types
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.relationship_type_enum)) k (v)
    group by
      u.id
  ),
  rand_sex as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as orients
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.sexual_orientation_enum)) k (v)
    group by
      u.id
  )
insert into
  vow.lifestyle_preferences (
    user_id,
    relationship_intent,
    relationship_type,
    sexual_orientation,
    family_plan,
    personality_type,
    communication_pref,
    love_language,
    video_game,
    zodiac_sign
  )
select
  u.id,
  (
    array[
      'long_term'::vow.relationship_intent_enum,
      'short_term'::vow.relationship_intent_enum,
      'new_friends'::vow.relationship_intent_enum,
      'not_sure'::vow.relationship_intent_enum,
      'not_serious'::vow.relationship_intent_enum,
      'want_married'::vow.relationship_intent_enum
    ]
  ) [floor(random() * 6 + 1)],
  -- relationship_type
  rr.types[1:floor(random() * 4 + 1)],
  -- sexual_orientation
  rs.orients[1:floor(random() * 6 + 1)],
  (
    array[
      'want_kids'::vow.family_plan_enum,
      'dont_want_kids'::vow.family_plan_enum,
      'indifferent'::vow.family_plan_enum,
      'have_kids'::vow.family_plan_enum,
      'have_kids_but_dont_want_more'::vow.family_plan_enum,
      'have_kids_but_open_to_more'::vow.family_plan_enum,
      'dont_have_kids_but_want_some'::vow.family_plan_enum
    ]
  ) [floor(random() * 7 + 1)],
  (
    array[
      'istj'::vow.personality_type_enum,
      'isfj'::vow.personality_type_enum,
      'infj'::vow.personality_type_enum,
      'intj'::vow.personality_type_enum,
      'istp'::vow.personality_type_enum,
      'isfp'::vow.personality_type_enum,
      'infp'::vow.personality_type_enum,
      'intp'::vow.personality_type_enum,
      'estp'::vow.personality_type_enum,
      'esfp'::vow.personality_type_enum,
      'enfp'::vow.personality_type_enum,
      'entp'::vow.personality_type_enum,
      'estj'::vow.personality_type_enum,
      'esfj'::vow.personality_type_enum,
      'enfj'::vow.personality_type_enum,
      'entj'::vow.personality_type_enum
    ]
  ) [floor(random() * 16 + 1)],
  (
    array[
      'texting'::vow.communication_pref_enum,
      'irl'::vow.communication_pref_enum,
      'video_calls'::vow.communication_pref_enum,
      'phone_calls'::vow.communication_pref_enum
    ]
  ) [floor(random() * 4 + 1)],
  (
    array[
      'words'::vow.love_language_enum,
      'acts'::vow.love_language_enum,
      'gifts'::vow.love_language_enum,
      'quality_time'::vow.love_language_enum,
      'touch'::vow.love_language_enum
    ]
  ) [floor(random() * 5 + 1)],
  (
    array[
      'never'::vow.video_game_enum,
      'rarely'::vow.video_game_enum,
      'occasionally'::vow.video_game_enum,
      'sometimes'::vow.video_game_enum,
      'often'::vow.video_game_enum,
      'very_often'::vow.video_game_enum,
      'daily'::vow.video_game_enum
    ]
  ) [floor(random() * 7 + 1)],
  (
    array[
      'aries'::vow.zodiac_sign_enum,
      'taurus'::vow.zodiac_sign_enum,
      'gemini'::vow.zodiac_sign_enum,
      'cancer'::vow.zodiac_sign_enum,
      'leo'::vow.zodiac_sign_enum,
      'virgo'::vow.zodiac_sign_enum,
      'libra'::vow.zodiac_sign_enum,
      'scorpio'::vow.zodiac_sign_enum,
      'sagittarius'::vow.zodiac_sign_enum,
      'capricorn'::vow.zodiac_sign_enum,
      'aquarius'::vow.zodiac_sign_enum,
      'pisces'::vow.zodiac_sign_enum
    ]
  ) [floor(random() * 12 + 1)]
from
  user_pool u
  join rand_rel rr on u.id = rr.id
  join rand_sex rs on u.id = rs.id;

-- 5) habits
with
  user_pool as (
    select
      id
    from
      vow.users
    limit
      1000
  ),
  rand_pets as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as p
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.pet_enum)) k (v)
    group by
      u.id
  )
insert into
  vow.habits (user_id, smoking, drinking, drugs, sports, pets)
select
  u.id,
  (
    array[
      'social_smoker'::vow.smoking_enum,
      'smoker'::vow.smoking_enum,
      'non_smoker'::vow.smoking_enum,
      'try_to_stop'::vow.smoking_enum
    ]
  ) [floor(random() * 4 + 1)],
  (
    array[
      'yes'::vow.drinking_enum,
      'never'::vow.drinking_enum,
      'rarely'::vow.drinking_enum,
      'regularly'::vow.drinking_enum,
      'socially'::vow.drinking_enum,
      'only_during_weekends'::vow.drinking_enum
    ]
  ) [floor(random() * 6 + 1)],
  (random() < 0.1),
  (
    array[
      'never'::vow.sport_enum,
      'occasionally'::vow.sport_enum,
      'regularly'::vow.sport_enum,
      'always'::vow.sport_enum,
      'addict'::vow.sport_enum
    ]
  ) [floor(random() * 5 + 1)],
  -- pets
  rp.p[1:floor(random() * 23 + 1)]
from
  user_pool u
  join rand_pets rp on u.id = rp.id;

-- 6) media (3 per user), blur_rate safe numeric(4,2)
insert into
  vow.media (
    id,
    user_id,
    url,
    type,
    is_validated,
    blur_rate,
    position
  )
select
  gen_random_uuid (),
  u.id,
  (
    'https://example.com/media/' || gen_random_uuid () || '.jpg'
  ),
  (
    array[
      'picture'::vow.media_type_enum,
      'video'::vow.media_type_enum,
      'gif'::vow.media_type_enum
    ]
  ) [floor(random() * 3 + 1)],
  (random() < 0.8),
  (random() * 9.99)::numeric(4, 2),
  (floor(random() * 4) + 1)
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u,
  generate_series(1, 3);

-- 7) actions (~2000 random actions)
insert into
  vow.actions (
    id,
    actor_id,
    target_id,
    action_type,
    origin,
    metadata
  )
select
  gen_random_uuid (),
  a.id,
  b.id,
  (
    array[
      'like'::vow.action_type_enum,
      'pass'::vow.action_type_enum,
      'super_like'::vow.action_type_enum,
      'super_message'::vow.action_type_enum,
      'revert'::vow.action_type_enum,
      'delete'::vow.action_type_enum,
      'report'::vow.action_type_enum,
      'block'::vow.action_type_enum
    ]
  ) [floor(random() * 8 + 1)],
  (
    array[
      'swipe_deck'::vow.origin_enum,
      'explore'::vow.origin_enum,
      'top_picks'::vow.origin_enum
    ]
  ) [floor(random() * 3 + 1)],
  jsonb_build_object('score', round(random() * 100))
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) a
  join (
    select
      id
    from
      vow.users
    limit
      1000
  ) b on a.id <> b.id
where
  random() < 0.5
limit
  2000;

-- 8) daily_quotas
insert into
  vow.daily_quotas (user_id, swipe_count, origin, last_reset)
select
  id,
  (floor(random() * 100)::int),
  (
    array['swipe_deck'::vow.origin_enum, 'explore'::vow.origin_enum, 'top_picks'::vow.origin_enum]
  )[floor(random() * 3 + 1)::int],
  now() - (floor(random() * 30) || ' days')::interval
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u;

-- 9) matches (~500). Canonical order (user_one_id < user_two_id) for unique constraint.
insert into
  vow.matches (id, user_one_id, user_two_id, match_score)
select
  gen_random_uuid (),
  a.id,
  b.id,
  round(random() * 100)::double precision
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) a
  join (
    select
      id
    from
      vow.users
    limit
      1000
  ) b on a.id < b.id
where
  random() < 0.01
limit
  500;

-- 10) top_picks (~1000)
insert into
  vow.top_picks (user_id, suggested_user_id)
select
  a.id,
  b.id
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) a
  join (
    select
      id
    from
      vow.users
    limit
      1000
  ) b on a.id <> b.id
where
  random() < 0.02
limit
  1000;

-- 11) messages (up to ~2000)
insert into
  vow.messages (
    id,
    match_id,
    sender_id,
    body,
    content_type,
    sent_at
  )
select
  gen_random_uuid (),
  m.id,
  (
    case
      when random() < 0.5 then m.user_one_id
      else m.user_two_id
    end
  ),
  (
    array[
      'Salut !',
      'Bonjour, ça va ?',
      'Hey, tu fais quoi ?',
      'Hello!',
      'Hi :)'
    ]
  ) [floor(random() * 5 + 1)],
  'text'::vow.content_type_enum,
  now() - (floor(random() * 20) || ' days')::interval
from
  vow.matches m
limit
  2000;

-- 12) message_reactions (~1500)
insert into
  vow.message_reactions (message_id, user_id, emoji)
select
  msg.id,
  (
    case
      when random() < 0.5 then msg.sender_id
      else (
        select
          id
        from
          vow.users
        order by
          random()
        limit
          1
      )
    end
  ),
  (array['❤️', '👍', '😂', '🔥', '😮']) [floor(random() * 5 + 1)]
from
  (
    select
      id,
      sender_id
    from
      vow.messages
    order by
      random()
    limit
      1500
  ) msg;

-- 13) app_settings
insert into
  vow.app_settings (
    user_id,
    language,
    theme_mode,
    measurement_unit,
    distance_unit,
    autoplay_videos,
    notifications,
    is_ghost_mode
  )
select
  id,
  (
    array[
      'fr'::vow.app_settings_language_enum,
      'en'::vow.app_settings_language_enum,
      'sp'::vow.app_settings_language_enum,
      'it'::vow.app_settings_language_enum,
      'po'::vow.app_settings_language_enum,
      'de'::vow.app_settings_language_enum
    ]
  ) [floor(random() * 6 + 1)],
  (
    array[
      'light'::vow.app_settings_theme_mode_enum,
      'dark'::vow.app_settings_theme_mode_enum,
      'system'::vow.app_settings_theme_mode_enum
    ]
  ) [floor(random() * 3 + 1)],
  (
    array[
      'metric'::vow.measurement_unit_enum,
      'imperial'::vow.measurement_unit_enum
    ]
  ) [floor(random() * 2 + 1)],
  (
    array[
      'km'::vow.distance_unit_enum,
      'miles'::vow.distance_unit_enum
    ]
  ) [floor(random() * 2 + 1)],
  (
    array[
      'always'::vow.autoplay_video_enum,
      'wifi'::vow.autoplay_video_enum,
      'never'::vow.autoplay_video_enum
    ]
  ) [floor(random() * 3 + 1)],
  jsonb_build_object('email', (random() < 0.7)),
  (random() < 0.05)
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u;

-- 14) discovery_filters
insert into
  vow.discovery_filters (
    user_id,
    min_age,
    max_age,
    age_flexible,
    max_distance,
    distance_flexible,
    interested_in
  )
select
  id,
  18 + floor(random() * 20)::int,
  30 + floor(random() * 30)::int,
  (random() < 0.2),
  10 + floor(random() * 190)::int,
  (random() < 0.3),
  (
    array[
      'men'::vow.interested_in_enum,
      'women'::vow.interested_in_enum,
      'beyond_binary'::vow.interested_in_enum,
      'everyone'::vow.interested_in_enum
    ]
  ) [floor(random() * 4 + 1)]
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u;

-- 15) premium_filters
with
  user_pool as (
    select
      id
    from
      vow.users
    limit
      1000
  ),
  rand_lang_req as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as l
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.app_settings_language_enum)) k (v)
    group by
      u.id
  )
insert into
  vow.premium_filters (
    user_id,
    min_height,
    max_height,
    required_education,
    required_verified_status,
    required_languages
  )
select
  u.id,
  150 + floor(random() * 50)::int,
  160 + floor(random() * 60)::int,
  (
    array[
      'high_school'::vow.education_level_enum,
      'bachelor'::vow.education_level_enum,
      'master'::vow.education_level_enum,
      'phd'::vow.education_level_enum
    ]
  ) [floor(random() * 4 + 1)],
  (random() < 0.3),
  --required_languages
  rl.l[1:floor(random() * 6 + 1)]
from
  user_pool u
  join rand_lang_req rl on u.id = rl.id;

-- 16) premium_plus_filters
with
  user_pool as (
    select
      id
    from
      vow.users
    limit
      1000
  ),
  zodiac_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.zodiac_sign_enum)) v
    group by
      u.id
  ),
  smoke_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.smoking_enum)) v
    group by
      u.id
  ),
  drink_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.drinking_enum)) v
    group by
      u.id
  ),
  family_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.family_plan_enum)) v
    group by
      u.id
  ),
  pets_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.pet_enum)) v
    group by
      u.id
  )
insert into
  vow.premium_plus_filters (
    user_id,
    required_zodiac_sign,
    required_smoking_habit,
    required_drinking_habit,
    required_family_plans,
    required_pets
  )
select
  u.id,
  z.vals[1:floor(random() * 12 + 1)],
  s.vals[1:floor(random() * 4 + 1)],
  d.vals[1:floor(random() * 6 + 1)],
  f.vals[1:floor(random() * 7 + 1)],
  p.vals[1:floor(random() * 18 + 1)]
from
  user_pool u
  join zodiac_prep z on u.id = z.id
  join smoke_prep s on u.id = s.id
  join drink_prep d on u.id = d.id
  join family_prep f on u.id = f.id
  join pets_prep p on u.id = p.id;

-- 17) subscriptions (for ~20% of users)
insert into
  vow.subscriptions (
    id,
    user_id,
    tier,
    status,
    billing_cycle,
    expires_at
  )
select
  gen_random_uuid (),
  id,
  (
    array[
      'plus'::vow.subscription_tier_enum,
      'gold'::vow.subscription_tier_enum,
      'platinum'::vow.subscription_tier_enum
    ]
  ) [floor(random() * 3 + 1)],
  (
    array[
      'activated'::vow.subscription_status_enum,
      'expired'::vow.subscription_status_enum,
      'past_due'::vow.subscription_status_enum
    ]
  ) [floor(random() * 3 + 1)],
  (
    array[
      'weekly'::vow.billing_cycle_enum,
      'monthly'::vow.billing_cycle_enum,
      'semiannually'::vow.billing_cycle_enum,
      'annually'::vow.billing_cycle_enum
    ]
  ) [floor(random() * 4 + 1)],
  now() + (floor(random() * 365) || ' days')::interval
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u
where
  random() < 0.2;

-- 18) user_wallets
insert into
  vow.user_wallets (
    user_id,
    super_likes_count,
    super_messages_count,
    boosts_count,
    reverts_count
  )
select
  id,
  floor(random() * 10)::int,
  floor(random() * 5)::int,
  floor(random() * 3)::int,
  floor(random() * 2)::int
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u;

-- 19) blocked_contacts (~2% of users)
insert into
  vow.blocked_contacts (id, user_id, phone_hash)
select
  gen_random_uuid (),
  id,
  md5((floor(random() * 1000000000))::text)
from
  (
    select
      id
    from
      vow.users
    limit
      1000
  ) u;

-- 20) profile_questions
insert into
  vow.profile_questions (user_id, content)
select
  id,
  jsonb_build_array(
    (
      array[
        'J''aime voyager',
        'Fan de cuisine',
        'Aime le sport',
        'Lecture passion'
      ]
    ) [floor(random() * 4 + 1)]
  )
from
  (
    select
      user_id as id
    from
      vow.profiles
    limit
      1000
  ) p;

-- 21) badges (~30% of users)
with
  user_pool as (
    select
      id
    from
      vow.users
    where
      random() < 0.3
    limit
      1000
  ),
  rand_badges as (
    select
      u.id,
      array_agg(
        k.v
        order by
          random()
      ) as b
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.badge_enum)) k (v)
    group by
      u.id
  )
insert into
  vow.badges (id, user_id, name, unlocked_at)
select
  gen_random_uuid (),
  u.id,
  -- badge name
  rb.b[1:floor(random() * 15 + 1)],
  now()
from
  user_pool u
  join rand_badges rb on u.id = rb.id;

-- 22) achievements
with
  user_pool as (
    select
      id
    from
      vow.users
    limit
      1000
  ),
  kind_prep as (
    select
      u.id,
      array_agg(
        v
        order by
          random()
      ) as vals
    from
      user_pool u
      cross join lateral unnest(enum_range(null::vow.achievement_kind_enum)) v
    group by
      u.id
  )
insert into
  vow.achievements (id, user_id, kind, progress, goal, unlocked_at)
select
  gen_random_uuid (),
  u.id,
  k.vals[1:floor(random() * 3 + 1)],
  floor(random() * 100)::int,
  100,
  now()
from
  user_pool u
  join kind_prep k on u.id = k.id;

commit;
