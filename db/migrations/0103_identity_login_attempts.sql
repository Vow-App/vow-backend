set search_path = identity, vow, public;

create table if not exists identity.login_attempts (
  id uuid not null default gen_random_uuid(),
  login text,
  ip inet,
  success boolean not null,
  created_at timestamp with time zone not null default now(),
  constraint identity_login_attempts_pkey primary key (id)
);

create index if not exists identity_login_attempts_login_idx on identity.login_attempts (login);
create index if not exists identity_login_attempts_ip_idx on identity.login_attempts (ip);
create index if not exists identity_login_attempts_created_at_idx on identity.login_attempts (created_at);
