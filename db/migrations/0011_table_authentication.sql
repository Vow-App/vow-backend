set search_path = vow, public;

create table if not exists vow.authentication (
  user_id uuid not null,
  login text not null,
  password_hash text not null,
  created_at timestamp with time zone not null default now(),
  constraint authentication_pkey primary key (user_id),
  constraint authentication_login_key unique (login),
  constraint authentication_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists authentication_login_idx on vow.authentication (login);
