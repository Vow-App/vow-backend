set search_path = vow, public;

create table if not exists vow.users (
  id uuid not null default gen_random_uuid (),
  email text,
  phone_number text,
  is_verified boolean not null default false,
  account_status vow.account_status_enum not null default 'activated'::vow.account_status_enum,
  location geography,
  is_deleted boolean not null default false,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  constraint users_pkey primary key (id),
  constraint users_email_key unique (email),
  constraint users_phone_number_key unique (phone_number)
);

create index if not exists users_email_idx on vow.users (email);
create index if not exists users_phone_number_idx on vow.users (phone_number);
create index if not exists users_account_status_idx on vow.users (account_status);
create index if not exists users_is_deleted_idx on vow.users (is_deleted);
create index if not exists users_location_gist_idx on vow.users using gist (location);
