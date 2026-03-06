set search_path = vow, public;

create table if not exists vow.matches (
  id uuid not null default gen_random_uuid (),
  user_one_id uuid not null,
  user_two_id uuid not null,
  match_score double precision not null default 0,
  is_deleted boolean not null default false,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone default now(),
  constraint matches_pkey primary key (id),
  constraint matches_user_one_id_fkey foreign key(user_one_id) references vow.users (id) on delete cascade,
  constraint matches_user_two_id_fkey foreign key(user_two_id) references vow.users (id) on delete cascade
);

create index if not exists matches_user_one_id_idx on vow.matches (user_one_id);
create index if not exists matches_user_two_id_idx on vow.matches (user_two_id);
create index if not exists matches_is_deleted_idx on vow.matches (is_deleted);
