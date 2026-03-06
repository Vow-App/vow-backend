set search_path = vow, public;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'action_type_enum' and n.nspname = 'vow'
  ) then
    create type vow.action_type_enum as enum ('like','pass','super_like','super_message','revert','delete','report','block');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'origin_enum' and n.nspname = 'vow'
  ) then
    create type vow.origin_enum as enum ('swipe_deck','explore','top_picks');
  end if;
end$$;
