set search_path = vow, public;

create table if not exists vow.messages (
  id uuid not null default gen_random_uuid (),
  match_id uuid not null,
  sender_id uuid not null,
  parent_message_id uuid,
  metadata jsonb,
  content_type vow.content_type_enum default 'text'::vow.content_type_enum,
  body text,
  is_edited boolean not null default false,
  edit_history jsonb,
  sent_at timestamp with time zone default now(),
  delivered_at timestamp with time zone,
  read_at timestamp with time zone,
  edited_at timestamp with time zone,
  constraint messages_pkey primary key (id),
  constraint messages_match_id_fkey foreign key(match_id) references vow.matches (id) on delete cascade,
  constraint messages_sender_id_fkey foreign key(sender_id) references vow.users (id) on delete cascade,
  constraint messages_parent_message_id_fkey foreign key(parent_message_id) references vow.messages (id) on delete cascade
);

create index if not exists messages_match_id_idx on vow.messages (match_id);
create index if not exists messages_sender_id_idx on vow.messages (sender_id);
create index if not exists messages_parent_message_id_idx on vow.messages (parent_message_id);
create index if not exists messages_sent_at_idx on vow.messages (sent_at);
create index if not exists messages_metadata_gin_idx on vow.messages using gin (metadata);
create index if not exists messages_edit_history_gin_idx on vow.messages using gin (edit_history);
