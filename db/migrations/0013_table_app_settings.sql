set search_path = vow, public;

create table if not exists vow.app_settings (
  user_id uuid not null,
  language vow.app_settings_language_enum not null,
  theme_mode vow.app_settings_theme_mode_enum not null,
  measurement_unit vow.measurement_unit_enum not null,
  distance_unit vow.distance_unit_enum not null,
  notifications jsonb,
  is_ghost_mode boolean not null default false,
  autoplay_videos vow.autoplay_video_enum not null,
  constraint app_settings_pkey primary key (user_id),
  constraint app_settings_user_id_fkey foreign key(user_id) references vow.users (id) on delete cascade
);

create index if not exists app_settings_notifications_gin_idx on vow.app_settings using gin (notifications);
