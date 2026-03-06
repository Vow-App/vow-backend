set search_path = vow, public;

create table if not exists vow.blocked_contacts (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  phone_hash text not null,
  created_at timestamp with time zone not null default now(),
  constraint blocked_contacts_pkey primary key (id),
  constraint blocked_contacts_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists blocked_contacts_user_id_idx on vow.blocked_contacts (user_id);
create index if not exists blocked_contacts_phone_hash_idx on vow.blocked_contacts (phone_hash);
