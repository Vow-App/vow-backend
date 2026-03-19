set search_path = vow, public;

-- Perf for discovery:
-- - exclude likes/passes from actor_id -> target_id
-- - exclude blocks in both directions (actor_id -> target_id + action_type)
create index if not exists actions_actor_target_type_idx
  on vow.actions (actor_id, target_id, action_type);

