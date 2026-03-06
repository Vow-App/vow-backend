set search_path = vow, public;

create table if not exists vow.top_picks (
  user_id uuid not null,
  suggested_user_id uuid not null,
  created_at timestamp with time zone default now(),
  constraint top_picks_pkey primary key (user_id, suggested_user_id),
  constraint top_picks_user_id_fkey foreign key(user_id) references vow.users (id),
  constraint top_picks_suggested_user_id_fkey foreign key(suggested_user_id) references vow.users (id) on delete cascade
);

create index if not exists top_picks_suggested_user_id_idx on vow.top_picks (suggested_user_id);
