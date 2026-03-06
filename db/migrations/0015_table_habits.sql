set search_path = vow, public;

create table if not exists vow.habits (
  user_id uuid not null,
  smoking vow.smoking_enum,
  drinking vow.drinking_enum,
  drugs boolean not null,
  sports vow.sport_enum,
  pets vow.pet_enum[],
  constraint habits_pkey primary key (user_id),
  constraint habits_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists habits_smoking_idx on vow.habits (smoking);
create index if not exists habits_drinking_idx on vow.habits (drinking);
create index if not exists habits_pets_gin_idx on vow.habits using gin (pets);
