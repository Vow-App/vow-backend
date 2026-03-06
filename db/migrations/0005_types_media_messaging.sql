set search_path = vow, public;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'content_type_enum' and n.nspname = 'vow'
  ) then
    create type vow.content_type_enum as enum ('text','gif','audio');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'media_type_enum' and n.nspname = 'vow'
  ) then
    create type vow.media_type_enum as enum ('picture','video','gif','audio');
  end if;
end$$;
