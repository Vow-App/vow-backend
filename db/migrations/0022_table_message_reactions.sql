set search_path = vow, public;

create table if not exists vow.message_reactions (
  message_id uuid not null,
  user_id uuid not null,
  emoji text not null,
  created_at timestamp with time zone not null default now(),
  constraint message_reactions_message_id_fkey foreign key(message_id) references vow.messages (id) on delete cascade,
  constraint message_reactions_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists message_reactions_message_id_idx on vow.message_reactions (message_id);
create index if not exists message_reactions_user_id_idx on vow.message_reactions (user_id);
