set search_path = vow, public;

create table if not exists vow.achievements (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  kind vow.achievement_kind_enum[] not null,
  progress integer default 0,
  goal integer default 100,
  unlocked_at timestamp with time zone not null,
  constraint achievements_pkey primary key (id),
  constraint achievements_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists achievements_user_id_idx on vow.achievements (user_id);
create index if not exists achievements_kind_gin_idx on vow.achievements using gin (kind);
