set search_path = vow, public;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'subscription_tier_enum' and n.nspname = 'vow'
  ) then
    create type vow.subscription_tier_enum as enum ('plus','gold','platinum');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'subscription_status_enum' and n.nspname = 'vow'
  ) then
    create type vow.subscription_status_enum as enum ('activated','expired','past_due');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'billing_cycle_enum' and n.nspname = 'vow'
  ) then
    create type vow.billing_cycle_enum as enum ('weekly','monthly','semiannually','annually');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'achievement_kind_enum' and n.nspname = 'vow'
  ) then
    create type vow.achievement_kind_enum as enum ('login_streak','messages_sent','matches_made');
  end if;
end$$;
