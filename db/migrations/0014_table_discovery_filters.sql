set search_path = vow, public;

create table if not exists vow.discovery_filters (
  user_id uuid not null,
  min_age integer not null default 18,
  max_age integer not null default 100,
  age_flexible boolean not null default false,
  max_distance integer not null,
  distance_flexible boolean not null default false,
  interested_in vow.interested_in_enum not null,
  updated_at timestamp with time zone not null default now(),
  constraint discovery_filters_pkey primary key (user_id),
  constraint discovery_filters_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists discovery_filters_interested_in_idx on vow.discovery_filters (interested_in);
