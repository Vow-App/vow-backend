set search_path = vow, public;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'account_status_enum' and n.nspname = 'vow'
  ) then
    create type vow.account_status_enum as enum ('activated','banned','deleted');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'gender_enum' and n.nspname = 'vow'
  ) then
    create type vow.gender_enum as enum ('male','female','non_binary','other');
  end if;
end$$;

do $$
begin
  if not exists (
    select 1
    from pg_namespace n
    join pg_type t on t.typnamespace = n.oid
    where t.typname = 'pronoun_enum' and n.nspname = 'vow'
  ) then
    create type vow.pronoun_enum as enum ('she','her','he','him','they','them','xe','xem','fae','faer','e','ey','em','eir','ze','hir','zir','zie','hers','his','theirs');
  end if;
end$$;
