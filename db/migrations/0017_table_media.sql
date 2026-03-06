set search_path = vow, public;

create table if not exists vow.media (
  id uuid not null default gen_random_uuid (),
  user_id uuid not null,
  url text not null,
  type vow.media_type_enum not null,
  is_validated boolean not null default false,
  blur_rate numeric not null,
  position integer not null,
  created_at timestamp with time zone not null default now(),
  updated_at timestamp with time zone default now(),
  constraint media_pkey primary key (id),
  constraint media_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists media_user_id_idx on vow.media (user_id);
create index if not exists media_type_idx on vow.media (type);
create index if not exists media_is_validated_idx on vow.media (is_validated);
