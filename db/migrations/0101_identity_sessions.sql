set search_path = identity, vow, public;

create table if not exists identity.sessions (
  id uuid not null default gen_random_uuid(),
  user_id uuid not null,
  device_id text,
  user_agent text,
  ip inet,
  created_at timestamp with time zone not null default now(),
  last_seen_at timestamp with time zone,
  revoked_at timestamp with time zone,
  constraint identity_sessions_pkey primary key (id),
  constraint identity_sessions_user_id_fkey foreign key (user_id) references vow.users (id) on delete cascade
);

create index if not exists identity_sessions_user_id_idx on identity.sessions (user_id);
create index if not exists identity_sessions_revoked_at_idx on identity.sessions (revoked_at);
