set search_path = vow, public;

create table if not exists vow.subscriptions (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  tier vow.subscription_tier_enum not null,
  status vow.subscription_status_enum not null,
  billing_cycle vow.billing_cycle_enum not null,
  expires_at timestamp with time zone not null,
  created_at timestamp with time zone not null default now(),
  constraint subscriptions_pkey primary key (id),
  constraint subscriptions_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists subscriptions_user_id_idx on vow.subscriptions (user_id);
create index if not exists subscriptions_status_idx on vow.subscriptions (status);
create index if not exists subscriptions_expires_at_idx on vow.subscriptions (expires_at);
