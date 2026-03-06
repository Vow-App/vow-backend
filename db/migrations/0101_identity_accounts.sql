set search_path = identity, vow, public;

create table if not exists identity.accounts (
  user_id uuid not null,
  login text not null,
  password_hash text not null,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone not null default now(),
  constraint identity_accounts_pkey primary key (user_id),
  constraint identity_accounts_user_id_fkey foreign key (user_id) references vow.users (id) on delete cascade,
  constraint identity_accounts_login_key unique (login)
);

create index if not exists identity_accounts_login_idx on identity.accounts (login);
