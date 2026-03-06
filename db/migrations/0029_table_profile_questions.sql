set search_path = vow, public;

create table if not exists vow.profile_questions (
  user_id uuid not null,
  created_at timestamp with time zone default now(),
  content jsonb not null,
  constraint profile_questions_profile_id_fkey foreign key(user_id) references vow.profiles (user_id) on delete cascade
);

create index if not exists profile_questions_user_id_idx on vow.profile_questions (user_id);
create index if not exists profile_questions_created_at_idx on vow.profile_questions (created_at);
create index if not exists profile_questions_content_gin_idx on vow.profile_questions using gin (content);
