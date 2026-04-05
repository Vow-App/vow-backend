set search_path = vow, public;

alter table vow.daily_quotas
add column if not exists origin vow.origin_enum not null default 'swipe_deck';
