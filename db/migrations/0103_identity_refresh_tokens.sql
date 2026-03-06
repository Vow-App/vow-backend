set search_path = identity, vow, public;

create table if not exists identity.refresh_tokens (
  id uuid not null default gen_random_uuid(),
  session_id uuid not null,
  user_id uuid not null,
  token_hash text not null,
  rotated_from uuid,
  issued_at timestamp with time zone not null default now(),
  expires_at timestamp with time zone not null,
  revoked_at timestamp with time zone,
  reuse_detected_at timestamp with time zone,
  constraint identity_refresh_tokens_pkey primary key (id),
  constraint identity_refresh_tokens_session_id_fkey foreign key (session_id) references identity.sessions (id) on delete cascade,
  constraint identity_refresh_tokens_user_id_fkey foreign key (user_id) references vow.users (id) on delete cascade,
  constraint identity_refresh_tokens_rotated_from_fkey foreign key (rotated_from) references identity.refresh_tokens (id) on delete set null,
  constraint identity_refresh_tokens_token_hash_key unique (token_hash)
);

create index if not exists identity_refresh_tokens_session_id_idx on identity.refresh_tokens (session_id);
create index if not exists identity_refresh_tokens_user_id_idx on identity.refresh_tokens (user_id);
create index if not exists identity_refresh_tokens_expires_at_idx on identity.refresh_tokens (expires_at);
create index if not exists identity_refresh_tokens_revoked_at_idx on identity.refresh_tokens (revoked_at);
