set search_path = identity, vow, public;

create table if not exists identity.idempotency_keys (
  key text not null,
  user_id uuid,
  route text not null,
  request_hash text not null,
  response jsonb,
  created_at timestamp with time zone not null default now(),
  expires_at timestamp with time zone not null,
  constraint identity_idempotency_keys_pkey primary key (key),
  constraint identity_idempotency_keys_user_id_fkey foreign key (user_id) references vow.users (id) on delete set null
);

create index if not exists identity_idempotency_keys_user_id_idx on identity.idempotency_keys (user_id);
create index if not exists identity_idempotency_keys_expires_at_idx on identity.idempotency_keys (expires_at);
