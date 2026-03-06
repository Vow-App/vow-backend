set search_path = vow, public;

create table if not exists vow.user_wallets (
  user_id uuid not null,
  super_likes_count integer not null default 0,
  super_messages_count integer not null default 0,
  boosts_count integer not null default 0,
  reverts_count integer not null default 0,
  constraint user_wallets_pkey primary key (user_id),
  constraint user_wallets_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);
