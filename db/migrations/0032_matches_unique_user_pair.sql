-- Ensure at most one active match per user pair (canonical order user_one_id < user_two_id).
-- Idempotence: duplicate insert will fail with unique violation.
set search_path = vow, public;

alter table vow.matches
  add constraint matches_user_one_user_two_unique unique (user_one_id, user_two_id);
