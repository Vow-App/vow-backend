# GraphQL mapping: create-data.sql → GraphQL types

Source of truth: `db/create-data.sql` (schema `vow`). This document lists every table, column, enum, constraint, and index for GraphQL type generation.

---

## Enums (exact Postgres labels)

| Postgres type | Labels |
|---------------|--------|
| `vow.account_status_enum` | `activated`, `banned`, `deleted` |
| `vow.gender_enum` | `male`, `female`, `non_binary`, `other` |
| `vow.pronoun_enum` | `she`, `her`, `he`, `him`, `they`, `them`, `xe`, `xem`, `fae`, `faer`, `e`, `ey`, `em`, `eir`, `ze`, `hir`, `zir`, `zie`, `hers`, `his`, `theirs` |
| `vow.education_level_enum` | `high_school`, `bachelor`, `master`, `phd` |
| `vow.relationship_intent_enum` | `long_term`, `short_term`, `new_friends`, `not_sure`, `not_serious`, `want_married` |
| `vow.relationship_type_enum` | `monogamous`, `polyamorous`, `open`, `explore` |
| `vow.sexual_orientation_enum` | `straight`, `gay`, `lesbian`, `bisexual`, `pansexual`, `queer` |
| `vow.communication_pref_enum` | `texting`, `irl`, `video_calls`, `phone_calls` |
| `vow.love_language_enum` | `words`, `acts`, `gifts`, `quality_time`, `touch` |
| `vow.content_type_enum` | `text`, `gif`, `audio` |
| `vow.media_type_enum` | `picture`, `video`, `gif`, `audio` |
| `vow.action_type_enum` | `like`, `pass`, `super_like`, `super_message`, `revert`, `delete`, `report`, `block` |
| `vow.origin_enum` | `swipe_deck`, `explore`, `top_picks` |
| `vow.subscription_tier_enum` | `plus`, `gold`, `platinum` |
| `vow.subscription_status_enum` | `activated`, `expired`, `past_due` |
| `vow.billing_cycle_enum` | `weekly`, `monthly`, `semiannually`, `annually` |
| `vow.achievement_kind_enum` | `login_streak`, `messages_sent`, `matches_made` |
| `vow.app_settings_language_enum` | `fr`, `en`, `sp`, `it`, `po`, `de` |
| `vow.app_settings_theme_mode_enum` | `light`, `dark`, `system` |
| `vow.measurement_unit_enum` | `metric`, `imperial` |
| `vow.distance_unit_enum` | `km`, `miles` |
| `vow.autoplay_video_enum` | `always`, `wifi`, `never` |
| `vow.badge_enum` | `icon_bronze`, `icon_silver`, `icon_gold`, `top_match`, `new_user`, `verified`, `trending`, `active_member`, `community_helper`, `photo_star`, `conversation_starter`, `event_host`, `long_term_member`, `first_message`, `premium_subscriber` |
| `vow.country_code_enum` | (ISO 3166-1 alpha-3 codes: afg, ala, alb, …) |
| `vow.interested_in_enum` | `men`, `women`, `beyond_binary`, `everyone` |
| `vow.smoking_enum` | `social_smoker`, `smoker`, `non_smoker`, `try_to_stop` |
| `vow.drinking_enum` | `yes`, `never`, `rarely`, `regularly`, `socially`, `only_during_weekends` |
| `vow.family_plan_enum` | `want_kids`, `dont_want_kids`, `indifferent`, `have_kids`, `have_kids_but_dont_want_more`, `have_kids_but_open_to_more`, `dont_have_kids_but_want_some` |
| `vow.sport_enum` | `never`, `occasionally`, `regularly`, `always`, `addict` |
| `vow.pet_enum` | `none`, `other`, `i_want_pet`, `not_yet`, `allergic_to_pets`, `dog`, `cat`, `fish`, `bird`, `hamster`, `rabbit`, `turtle`, `snake`, `lizard`, `ferret`, `guinea`, `parrot`, `horse`, `chicken`, `hedgehog`, `tarantula`, `mini`, `goat` |
| `vow.personality_type_enum` | `istj`, `isfj`, `infj`, `intj`, `istp`, `isfp`, `infp`, `intp`, `estp`, `esfp`, `enfp`, `entp`, `estj`, `esfj`, `enfj`, `entj` |
| `vow.zodiac_sign_enum` | `aries`, `taurus`, `gemini`, `cancer`, `leo`, `virgo`, `libra`, `scorpio`, `sagittarius`, `capricorn`, `aquarius`, `pisces` |
| `vow.video_game_enum` | `never`, `rarely`, `occasionally`, `sometimes`, `often`, `very_often`, `daily` |

---

## Tables

### vow.users (create-data.sql L359–369)

| Column | Postgres type | Nullable | Default | Notes |
|--------|----------------|----------|---------|--------|
| id | uuid | NOT NULL | gen_random_uuid() | PK |
| email | text | YES | — | UNIQUE |
| phone_number | text | YES | — | UNIQUE |
| is_verified | boolean | NOT NULL | false | |
| account_status | account_status_enum | NOT NULL | 'activated' | |
| location | geography | YES | — | GiST index recommended |
| is_deleted | boolean | NOT NULL | false | |
| created_at | timestamptz | NOT NULL | now() | |
| updated_at | timestamptz | NOT NULL | now() | |

- **PK:** id  
- **Indexes:** GiST on `location` for geo queries  

---

### vow.achievements (L372–380)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_id | uuid | NOT NULL | — |
| kind | achievement_kind_enum[] | NOT NULL | — |
| progress | integer | YES | 0 |
| goal | integer | YES | 100 |
| unlocked_at | timestamptz | NOT NULL | — |

- **PK:** id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.actions (L382–393)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| actor_id | uuid | NOT NULL | — |
| target_id | uuid | NOT NULL | — |
| action_type | action_type_enum | NOT NULL | — |
| origin | origin_enum | NOT NULL | — |
| metadata | jsonb | YES | — |
| created_at | timestamptz | YES | now() |

- **PK:** id  
- **FK:** actor_id → vow.users(id) ON DELETE CASCADE; target_id → vow.users(id) ON DELETE CASCADE  
- **Indexes:** GIN on metadata if filtered  

---

### vow.app_settings (L395–406)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| language | app_settings_language_enum | NOT NULL | — |
| theme_mode | app_settings_theme_mode_enum | NOT NULL | — |
| measurement_unit | measurement_unit_enum | NOT NULL | — |
| distance_unit | distance_unit_enum | NOT NULL | — |
| notifications | jsonb | YES | — |
| is_ghost_mode | boolean | NOT NULL | false |
| autoplay_videos | autoplay_video_enum | NOT NULL | — |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.authentication (L408–416)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| login | text | NOT NULL | — |
| password_hash | text | NOT NULL | — |
| created_at | timestamptz | NOT NULL | now() |

- **PK:** user_id  
- **UNIQUE:** login  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.badges (L418–425)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_id | uuid | NOT NULL | — |
| name | badge_enum[] | NOT NULL | — |
| unlocked_at | timestamptz | NOT NULL | now() |

- **PK:** id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.blocked_contacts (L427–434)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_id | uuid | NOT NULL | — |
| phone_hash | text | NOT NULL | — |
| created_at | timestamptz | NOT NULL | now() |

- **PK:** id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.daily_quotas (L436–442)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| swipe_count | integer | NOT NULL | 0 |
| last_reset | timestamptz | YES | now() |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.discovery_filters (L444–455)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| min_age | integer | NOT NULL | 18 |
| max_age | integer | NOT NULL | 100 |
| age_flexible | boolean | NOT NULL | false |
| max_distance | integer | NOT NULL | — |
| distance_flexible | boolean | NOT NULL | false |
| interested_in | interested_in_enum | NOT NULL | — |
| updated_at | timestamptz | NOT NULL | now() |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.habits (L457–466)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| smoking | smoking_enum | YES | — |
| drinking | drinking_enum | YES | — |
| drugs | boolean | NOT NULL | — |
| sports | sport_enum | YES | — |
| pets | pet_enum[] | YES | — |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.lifestyle_preferences (L468–480)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| relationship_intent | relationship_intent_enum | YES | — |
| relationship_type | relationship_type_enum[] | YES | — |
| sexual_orientation | sexual_orientation_enum[] | YES | — |
| family_plan | family_plan_enum | YES | — |
| personality_type | personality_type_enum | YES | — |
| communication_pref | communication_pref_enum | YES | — |
| love_language | love_language_enum | YES | — |
| video_game | video_game_enum | YES | — |
| zodiac_sign | zodiac_sign_enum | YES | — |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.matches (L482–492)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_one_id | uuid | NOT NULL | — |
| user_two_id | uuid | NOT NULL | — |
| match_score | double precision | NOT NULL | 0 |
| is_deleted | boolean | NOT NULL | false |
| created_at | timestamptz | NOT NULL | now() |
| updated_at | timestamptz | YES | now() |

- **PK:** id  
- **FK:** user_one_id, user_two_id → vow.users(id) ON DELETE CASCADE  

---

### vow.media (L494–506)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_id | uuid | NOT NULL | — |
| url | text | NOT NULL | — |
| type | media_type_enum | NOT NULL | — |
| is_validated | boolean | NOT NULL | false |
| blur_rate | numeric | NOT NULL | — |
| position | integer | NOT NULL | — |
| created_at | timestamptz | NOT NULL | now() |
| updated_at | timestamptz | YES | now() |

- **PK:** id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.messages (L508–525)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| match_id | uuid | NOT NULL | — |
| sender_id | uuid | NOT NULL | — |
| parent_message_id | uuid | YES | — |
| metadata | jsonb | YES | — |
| content_type | content_type_enum | YES | 'text' |
| body | text | YES | — |
| is_edited | boolean | NOT NULL | false |
| edit_history | jsonb | YES | — |
| sent_at | timestamptz | YES | now() |
| delivered_at | timestamptz | YES | — |
| read_at | timestamptz | YES | — |
| edited_at | timestamptz | YES | — |

- **PK:** id  
- **FK:** match_id → vow.matches(id) ON DELETE CASCADE; sender_id → vow.users(id) ON DELETE CASCADE; parent_message_id → vow.messages(id) ON DELETE CASCADE  

---

### vow.message_reactions (L527–534)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| message_id | uuid | NOT NULL | — |
| user_id | uuid | NOT NULL | — |
| emoji | text | NOT NULL | — |
| created_at | timestamptz | NOT NULL | now() |

- **No PK/UNIQUE in DDL** (composite unique recommended: (message_id, user_id))  
- **FK:** message_id → vow.messages(id) ON DELETE CASCADE; user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.premium_filters (L536–545)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| min_height | integer | YES | — |
| max_height | integer | YES | — |
| required_education | education_level_enum | YES | — |
| required_verified_status | boolean | NOT NULL | — |
| required_languages | app_settings_language_enum[] | YES | — |
| required_relationship_intent | relationship_intent_enum | YES | — |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.premium_plus_filters (L547–556)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| required_zodiac_sign | zodiac_sign_enum[] | YES | — |
| required_smoking_habit | smoking_enum[] | YES | — |
| required_drinking_habit | drinking_enum[] | YES | — |
| required_family_plans | family_plan_enum[] | YES | — |
| required_pets | pet_enum[] | YES | — |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.profiles (L558–578)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| full_name | text | NOT NULL | — |
| bio | text | YES | — |
| birth_date | date | NOT NULL | — |
| gender | gender_enum | NOT NULL | — |
| city | text | YES | — |
| country | country_code_enum | YES | — |
| pronoun | pronoun_enum[] | YES | — |
| height | integer | YES | — |
| fun_fact | jsonb | YES | — |
| job_title | text | YES | — |
| company | text | YES | — |
| school | text | YES | — |
| education_level | education_level_enum | YES | — |
| spoken_languages | app_settings_language_enum[] | YES | — |
| interests | jsonb | YES | — |

- **PK:** user_id  
- **CHECK:** birth_date <= (CURRENT_DATE - 18 years) (or null; L562–564 redundant with NOT NULL)  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.profile_questions (L580–585)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| created_at | timestamptz | YES | now() |
| content | jsonb | NOT NULL | — |

- **No PK in DDL** (one row per user implied; consider PK user_id)  
- **FK:** user_id → vow.profiles(user_id) ON DELETE CASCADE  

---

### vow.subscriptions (L587–596)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| id | uuid | NOT NULL | gen_random_uuid() |
| user_id | uuid | NOT NULL | — |
| tier | subscription_tier_enum | NOT NULL | — |
| status | subscription_status_enum | NOT NULL | — |
| billing_cycle | billing_cycle_enum | NOT NULL | — |
| expires_at | timestamptz | NOT NULL | — |
| created_at | timestamptz | NOT NULL | now() |

- **PK:** id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.top_picks (L598–606)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| suggested_user_id | uuid | NOT NULL | — |
| created_at | timestamptz | YES | now() |

- **PK:** (user_id, suggested_user_id)  
- **FK:** user_id → vow.users(id) (no ON DELETE); suggested_user_id → vow.users(id) ON DELETE CASCADE  

---

### vow.user_wallets (L608–616)

| Column | Postgres type | Nullable | Default |
|--------|----------------|----------|---------|
| user_id | uuid | NOT NULL | — |
| super_likes_count | integer | NOT NULL | 0 |
| super_messages_count | integer | NOT NULL | 0 |
| boosts_count | integer | NOT NULL | 0 |
| reverts_count | integer | NOT NULL | 0 |

- **PK:** user_id  
- **FK:** user_id → vow.users(id) ON DELETE CASCADE  

---

## Index recommendations

- **vow.users:** GiST index on `location` (geography).  
- **vow.actions:** Index on (actor_id, target_id, created_at) for feed/lookup; GIN on metadata if filtered.  
- **vow.messages:** Index on (match_id, sent_at) for conversation pagination.  
- **vow.message_reactions:** Composite UNIQUE (message_id, user_id) if one reaction per user per message.  
- **vow.matches:** Unique-like constraint or index on (least(user_one_id, user_two_id), greatest(user_one_id, user_two_id)) to avoid duplicate pairs.

---

## GraphQL type → table mapping

- **User** ↔ vow.users  
- **Profile** ↔ vow.profiles  
- **Match** ↔ vow.matches  
- **Message** ↔ vow.messages  
- **Media** ↔ vow.media  
- **Action** ↔ vow.actions  
- **Subscription** ↔ vow.subscriptions  
- **Achievement**, **Badge**, **AppSettings**, **Authentication**, **BlockedContact**, **DailyQuota**, **DiscoveryFilters**, **Habits**, **LifestylePreferences**, **MessageReaction**, **PremiumFilters**, **PremiumPlusFilters**, **ProfileQuestion**, **TopPick**, **UserWallet** ↔ same-named tables (singularized where appropriate).
