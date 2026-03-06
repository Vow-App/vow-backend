set search_path = vow, public;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'education_level_enum' and n.nspname = 'vow'
  ) then
    create type vow.education_level_enum as enum ('high_school','bachelor','master','phd');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'relationship_intent_enum' and n.nspname = 'vow'
  ) then
    create type vow.relationship_intent_enum as enum ('long_term','short_term','new_friends','not_sure','not_serious','want_married');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'relationship_type_enum' and n.nspname = 'vow'
  ) then
    create type vow.relationship_type_enum as enum ('monogamous','polyamorous','open','explore');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'sexual_orientation_enum' and n.nspname = 'vow'
  ) then
    create type vow.sexual_orientation_enum as enum ('straight','gay','lesbian','bisexual','pansexual','queer');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'communication_pref_enum' and n.nspname = 'vow'
  ) then
    create type vow.communication_pref_enum as enum ('texting','irl','video_calls','phone_calls');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'love_language_enum' and n.nspname = 'vow'
  ) then
    create type vow.love_language_enum as enum ('words','acts','gifts','quality_time','touch');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'app_settings_language_enum' and n.nspname = 'vow'
  ) then
    create type vow.app_settings_language_enum as enum ('fr','en','sp','it','po','de');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'app_settings_theme_mode_enum' and n.nspname = 'vow'
  ) then
    create type vow.app_settings_theme_mode_enum as enum ('light','dark','system');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'measurement_unit_enum' and n.nspname = 'vow'
  ) then
    create type vow.measurement_unit_enum as enum ('metric','imperial');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'distance_unit_enum' and n.nspname = 'vow'
  ) then
    create type vow.distance_unit_enum as enum ('km','miles');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'autoplay_video_enum' and n.nspname = 'vow'
  ) then
    create type vow.autoplay_video_enum as enum ('always','wifi','never');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'badge_enum' and n.nspname = 'vow'
  ) then
    create type vow.badge_enum as enum ('icon_bronze','icon_silver','icon_gold','top_match','new_user','verified','trending','active_member','community_helper','photo_star','conversation_starter','event_host','long_term_member','first_message','premium_subscriber');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'country_code_enum' and n.nspname = 'vow'
  ) then
    create type vow.country_code_enum as enum ('afg','ala','alb','dza','asm','and','ago','aia','ata','atg','arg','arm','abw','aus','aut','aze','bhs','bhr','bgd','brb','blr','bel','blz','ben','bmu','btn','bol','bes','bih','bwa','bvt','bra','iot','brn','bgr','bfa','bdi','khm','cmr','can','cpv','cym','caf','tcd','chl','chn','cxr','cck','col','com','cog','cod','cok','cri','civ','hrv','cub','cuw','cyp','cze','dnk','dji','dma','dom','ecu','egy','slv','gnq','eri','est','eth','flk','fro','fji','fin','fra','guf','pyf','atf','gab','gmb','geo','deu','gha','gib','grc','grl','grd','glp','gum','gtm','ggy','gin','gnb','guy','hti','hmd','vat','hnd','hkg','hun','isl','ind','idn','irn','irq','irl','imn','isr','ita','jam','jpn','jey','jor','kaz','ken','kir','prk','kor','kwt','kgz','lao','lva','lbn','lso','lbr','lby','lie','ltu','lux','mac','mkd','mdg','mwi','mys','mdv','mli','mlt','mhl','mtq','mrt','mus','myt','mex','fsm','mda','mco','mng','mne','msr','mar','moz','mmr','nam','nru','npl','nld','ncl','nzl','nic','ner','nga','niu','nfk','mnp','nor','omn','pak','plw','pse','pan','png','pry','per','phl','pcn','pol','prt','pri','qat','reu','rou','rus','rwa','blm','shn','kna','lca','maf','spm','vct','wsm','smr','stp','sau','sen','srb','syc','sle','sgp','sxm','svk','svn','slb','som','zaf','sgs','ssd','esp','lka','sdn','sur','sjm','swz','swe','che','syr','twn','tjk','tza','tha','tls','tgo','tkl','ton','tto','tun','tur','tkm','tca','tuv','uga','ukr','are','gbr','usa','umi','ury','uzb','vut','ven','vnm','vgb','vir','wlf','esh','yem','zmb','zwe');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'interested_in_enum' and n.nspname = 'vow'
  ) then
    create type vow.interested_in_enum as enum ('men','women','beyond_binary','everyone');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'smoking_enum' and n.nspname = 'vow'
  ) then
    create type vow.smoking_enum as enum ('social_smoker','smoker','non_smoker','try_to_stop');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'drinking_enum' and n.nspname = 'vow'
  ) then
    create type vow.drinking_enum as enum ('yes','never','rarely','regularly','socially','only_during_weekends');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'family_plan_enum' and n.nspname = 'vow'
  ) then
    create type vow.family_plan_enum as enum ('want_kids','dont_want_kids','indifferent','have_kids','have_kids_but_dont_want_more','have_kids_but_open_to_more','dont_have_kids_but_want_some');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'sport_enum' and n.nspname = 'vow'
  ) then
    create type vow.sport_enum as enum ('never','occasionally','regularly','always','addict');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'pet_enum' and n.nspname = 'vow'
  ) then
    create type vow.pet_enum as enum ('none','other','i_want_pet','not_yet','allergic_to_pets','dog','cat','fish','bird','hamster','rabbit','turtle','snake','lizard','ferret','guinea','parrot','horse','chicken','hedgehog','tarantula','mini','goat');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'personality_type_enum' and n.nspname = 'vow'
  ) then
    create type vow.personality_type_enum as enum ('istj','isfj','infj','intj','istp','isfp','infp','intp','estp','esfp','enfp','entp','estj','esfj','enfj','entj');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'zodiac_sign_enum' and n.nspname = 'vow'
  ) then
    create type vow.zodiac_sign_enum as enum ('aries','taurus','gemini','cancer','leo','virgo','libra','scorpio','sagittarius','capricorn','aquarius','pisces');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'video_game_enum' and n.nspname = 'vow'
  ) then
    create type vow.video_game_enum as enum ('never','rarely','occasionally','sometimes','often','very_often','daily');
  end if;
end$$;
