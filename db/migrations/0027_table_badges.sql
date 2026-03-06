set search_path = vow, public;

create table if not exists vow.badges (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  name vow.badge_enum[] not null,
  unlocked_at timestamp with time zone not null default now(),
  constraint badges_pkey primary key (id),
  constraint badges_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists badges_user_id_idx on vow.badges (user_id);
create index if not exists badges_name_gin_idx on vow.badges using gin (name);
