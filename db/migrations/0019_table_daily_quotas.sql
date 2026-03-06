set search_path = vow, public;

create table if not exists vow.daily_quotas (
  user_id uuid not null,
  swipe_count integer not null default 0,
  last_reset timestamp with time zone default now(),
  constraint daily_quotas_pkey primary key (user_id),
  constraint daily_quotas_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);
