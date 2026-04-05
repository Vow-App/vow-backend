# Objets SQL par page (100% alignes schema reel)

Ce document est aligne sur les migrations actuelles du schema `vow`:
`users`, `profiles`, `media`, `actions`, `matches`, `messages`, `message_reactions`,
`daily_quotas`, `subscriptions`, `discovery_filters`, `premium_filters`,
`premium_plus_filters`, `lifestyle_preferences`, `habits`, `app_settings`, `top_picks`.

## Regles utilisees

- Toutes les colonnes ci-dessous existent dans le schema actuel.
- Les objets "page" sont construits via:
  - des `VIEW` (reutilisables),
  - et des requetes page parametrees quand il faut `:viewer_user_id`.
- Les noms d'enums (`action_type_enum`, `media_type_enum`, etc.) sont conserves sans inventer de valeurs.

---

## 1) Swipe

### 1.1 Vue de base candidates: `vow.v_swipe_candidate_base`

```sql
create or replace view vow.v_swipe_candidate_base as
select
  u.id as candidate_user_id,
  p.full_name,
  p.birth_date,
  p.bio,
  p.gender,
  p.city,
  p.country,
  p.job_title,
  p.company,
  p.school,
  p.interests,
  p.spoken_languages,
  u.is_verified,
  u.location as candidate_location,
  u.created_at as user_created_at,
  mtop.created_at as top_pick_created_at,
  -- photo principale = position 1 si presente, sinon premiere media validee
  coalesce(
    max(case when mm.position = 1 then mm.url end),
    min(mm.url)
  ) as main_media_url,
  array_remove(array_agg(mm.url order by mm.position), null) as media_urls
from vow.users u
join vow.profiles p on p.user_id = u.id
left join vow.media mm
  on mm.user_id = u.id
 and mm.is_validated = true
left join vow.top_picks mtop
  on mtop.suggested_user_id = u.id
where u.is_deleted = false
  and u.account_status = 'activated'
group by
  u.id, p.full_name, p.birth_date, p.bio, p.gender, p.city, p.country,
  p.job_title, p.company, p.school, p.interests, p.spoken_languages,
  u.is_verified, u.location, u.created_at, mtop.created_at;
```

### 1.2 Objet page swipe (requete parametree)

```sql
-- Parametre attendu: :viewer_user_id (uuid)
-- Optionnel: :limit, :offset
select
  b.candidate_user_id,
  b.full_name,
  extract(year from age(b.birth_date))::int as age,
  b.bio,
  b.gender,
  b.city,
  b.country,
  b.job_title,
  b.company,
  b.school,
  b.interests,
  b.spoken_languages,
  b.is_verified,
  b.main_media_url,
  b.media_urls,
  case
    when vu.location is not null and b.candidate_location is not null then
      round((st_distance(vu.location::geography, b.candidate_location::geography) / 1000.0)::numeric, 1)
    else null
  end as distance_km,
  dq.swipe_count,
  dq.last_reset,
  -- deja actionne par le viewer (sans supposer une valeur specifique de action_type_enum)
  exists (
    select 1
    from vow.actions a
    where a.actor_id = :viewer_user_id
      and a.target_id = b.candidate_user_id
  ) as already_actioned_by_viewer,
  -- le candidat a deja agi sur le viewer
  exists (
    select 1
    from vow.actions a2
    where a2.actor_id = b.candidate_user_id
      and a2.target_id = :viewer_user_id
  ) as candidate_already_actioned_viewer
from vow.v_swipe_candidate_base b
join vow.users vu on vu.id = :viewer_user_id
left join vow.daily_quotas dq on dq.user_id = :viewer_user_id
where b.candidate_user_id <> :viewer_user_id
  and not exists (
    select 1
    from vow.actions sa
    where sa.actor_id = :viewer_user_id
      and sa.target_id = b.candidate_user_id
  )
order by b.top_pick_created_at desc nulls last, b.user_created_at desc
limit :limit offset :offset;
```

---

## 2) Liste des matchs

### Vue: `vow.v_matches_list`

```sql
create or replace view vow.v_matches_list as
select
  m.id as match_id,
  m.user_one_id,
  m.user_two_id,
  m.match_score,
  m.created_at as matched_at,
  m.updated_at as match_updated_at,
  m.is_deleted
from vow.matches m
where m.is_deleted = false;
```

### Objet page matchs (requete parametree)

```sql
-- Parametre attendu: :viewer_user_id
with my_matches as (
  select
    ml.match_id,
    case
      when ml.user_one_id = :viewer_user_id then ml.user_two_id
      else ml.user_one_id
    end as other_user_id,
    ml.match_score,
    ml.matched_at
  from vow.v_matches_list ml
  where :viewer_user_id in (ml.user_one_id, ml.user_two_id)
),
last_msg as (
  select distinct on (msg.match_id)
    msg.match_id,
    msg.id as last_message_id,
    msg.body as last_message_body,
    msg.content_type as last_message_content_type,
    msg.sent_at as last_message_sent_at
  from vow.messages msg
  order by msg.match_id, msg.sent_at desc
)
select
  mm.match_id,
  mm.other_user_id,
  p.full_name as other_full_name,
  p.city as other_city,
  u.is_verified as other_is_verified,
  coalesce(
    max(case when md.position = 1 then md.url end),
    min(md.url)
  ) as other_main_media_url,
  mm.match_score,
  mm.matched_at,
  lm.last_message_id,
  lm.last_message_body,
  lm.last_message_content_type,
  lm.last_message_sent_at
from my_matches mm
join vow.users u on u.id = mm.other_user_id
join vow.profiles p on p.user_id = mm.other_user_id
left join vow.media md
  on md.user_id = mm.other_user_id
 and md.is_validated = true
left join last_msg lm on lm.match_id = mm.match_id
group by
  mm.match_id, mm.other_user_id, p.full_name, p.city, u.is_verified,
  mm.match_score, mm.matched_at,
  lm.last_message_id, lm.last_message_body, lm.last_message_content_type, lm.last_message_sent_at
order by coalesce(lm.last_message_sent_at, mm.matched_at) desc;
```

---

## 3) Conversation (detail match)

### Vue messages enrichis: `vow.v_conversation_messages`

```sql
create or replace view vow.v_conversation_messages as
select
  msg.id as message_id,
  msg.match_id,
  msg.sender_id,
  sp.full_name as sender_full_name,
  msg.parent_message_id,
  msg.content_type,
  msg.body,
  msg.metadata,
  msg.is_edited,
  msg.edit_history,
  msg.sent_at,
  msg.delivered_at,
  msg.read_at,
  msg.edited_at
from vow.messages msg
join vow.profiles sp on sp.user_id = msg.sender_id;
```

### Objet page conversation (requete parametree)

```sql
-- Parametres attendus: :match_id, :viewer_user_id
select
  c.message_id,
  c.match_id,
  c.sender_id,
  c.sender_full_name,
  c.parent_message_id,
  c.content_type,
  c.body,
  c.metadata,
  c.is_edited,
  c.edit_history,
  c.sent_at,
  c.delivered_at,
  c.read_at,
  c.edited_at,
  (c.sender_id = :viewer_user_id) as is_own_message,
  coalesce(
    (
      select jsonb_agg(
        jsonb_build_object(
          'user_id', r.user_id,
          'emoji', r.emoji,
          'created_at', r.created_at
        )
      )
      from vow.message_reactions r
      where r.message_id = c.message_id
    ),
    '[]'::jsonb
  ) as reactions
from vow.v_conversation_messages c
where c.match_id = :match_id
order by c.sent_at asc;
```

---

## 4) Profil utilisateur

### Vue: `vow.v_profile_page`

```sql
create or replace view vow.v_profile_page as
select
  u.id as user_id,
  u.is_verified,
  u.account_status,
  u.location,
  u.created_at as user_created_at,
  p.full_name,
  p.birth_date,
  p.bio,
  p.gender,
  p.city,
  p.country,
  p.pronoun,
  p.height,
  p.fun_fact,
  p.job_title,
  p.company,
  p.school,
  p.education_level,
  p.spoken_languages,
  p.interests,
  h.smoking,
  h.drinking,
  h.drugs,
  h.sports,
  h.pets,
  lp.relationship_intent,
  lp.relationship_type,
  lp.sexual_orientation,
  lp.family_plan,
  lp.personality_type,
  lp.communication_pref,
  lp.love_language,
  lp.video_game,
  lp.zodiac_sign,
  array_remove(array_agg(md.url order by md.position), null) as media_urls
from vow.users u
join vow.profiles p on p.user_id = u.id
left join vow.habits h on h.user_id = u.id
left join vow.lifestyle_preferences lp on lp.user_id = u.id
left join vow.media md
  on md.user_id = u.id
 and md.is_validated = true
where u.is_deleted = false
group by
  u.id, u.is_verified, u.account_status, u.location, u.created_at,
  p.full_name, p.birth_date, p.bio, p.gender, p.city, p.country, p.pronoun, p.height,
  p.fun_fact, p.job_title, p.company, p.school, p.education_level, p.spoken_languages, p.interests,
  h.smoking, h.drinking, h.drugs, h.sports, h.pets,
  lp.relationship_intent, lp.relationship_type, lp.sexual_orientation, lp.family_plan,
  lp.personality_type, lp.communication_pref, lp.love_language, lp.video_game, lp.zodiac_sign;
```

---

## 5) Parametres / filtres de decouverte

### Vue: `vow.v_discovery_settings_page`

```sql
create or replace view vow.v_discovery_settings_page as
select
  u.id as user_id,
  df.min_age,
  df.max_age,
  df.age_flexible,
  df.max_distance,
  df.distance_flexible,
  df.interested_in,
  pf.min_height,
  pf.max_height,
  pf.required_education,
  pf.required_verified_status,
  pf.required_languages,
  pf.required_relationship_intent,
  ppf.required_zodiac_sign,
  ppf.required_smoking_habit,
  ppf.required_drinking_habit,
  ppf.required_family_plans,
  ppf.required_pets,
  a.language,
  a.theme_mode,
  a.measurement_unit,
  a.distance_unit,
  a.notifications,
  a.is_ghost_mode,
  a.autoplay_videos
from vow.users u
left join vow.discovery_filters df on df.user_id = u.id
left join vow.premium_filters pf on pf.user_id = u.id
left join vow.premium_plus_filters ppf on ppf.user_id = u.id
left join vow.app_settings a on a.user_id = u.id
where u.is_deleted = false;
```

---

## 6) Abonnement + quota

### Vue: `vow.v_subscription_quota_page`

```sql
create or replace view vow.v_subscription_quota_page as
select
  u.id as user_id,
  s.id as subscription_id,
  s.tier,
  s.status,
  s.billing_cycle,
  s.expires_at,
  s.created_at as subscription_created_at,
  dq.swipe_count,
  dq.last_reset
from vow.users u
left join vow.subscriptions s on s.user_id = u.id
left join vow.daily_quotas dq on dq.user_id = u.id
where u.is_deleted = false;
```

---

## Notes importantes

- Je n'ai pas cree de vue "notifications feed" dediee, car il n'existe pas de table `vow.notifications` dans le schema actuel.
- Le champ `app_settings.notifications` (jsonb) est present et peut servir pour les preferences de notifications, pas pour un historique d'evenements.
- Certaines infos "UI-level" (ex: `unread_count`) necessitent une logique supplementaire applicative ou une table/colonne dediee.
