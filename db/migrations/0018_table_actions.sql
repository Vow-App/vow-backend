set search_path = vow, public;

create table if not exists vow.actions (
  id uuid not null default gen_random_uuid (),
  actor_id uuid not null,
  target_id uuid not null,
  action_type vow.action_type_enum not null,
  origin vow.origin_enum not null,
  metadata jsonb,
  created_at timestamp with time zone default now(),
  constraint actions_pkey primary key (id),
  constraint actions_actor_id_fkey foreign key(actor_id) references vow.users (id) on delete cascade,
  constraint actions_target_id_fkey foreign key(target_id) references vow.users (id) on delete cascade
);

create index if not exists actions_actor_id_idx on vow.actions (actor_id);
create index if not exists actions_target_id_idx on vow.actions (target_id);
create index if not exists actions_action_type_idx on vow.actions (action_type);
create index if not exists actions_origin_idx on vow.actions (origin);
create index if not exists actions_metadata_gin_idx on vow.actions using gin (metadata);
