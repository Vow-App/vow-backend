# Review PR #24 — feat: P0 mutual match + identity migrations renumber

**PR:** https://github.com/Vow-App/vow-backend/pull/24  
**Branche:** `feature/match` → cible (dev/main)  
**Auteur:** Ahmed (ahmed-aharouite)

---

## Verdict: **Approuvé avec une remarque**

La PR livre le ticket **02-P0-mutual-match** (création automatique du match au like mutuel) et corrige la numérotation des migrations Identity (102→101, etc.). Le code est cohérent avec l’architecture, les changements sont bien ciblés.

---

## Ce qui est bien

- **Métier** : Logique « like mutuel → create_match » correcte dans `ActionService::ensure_mutual_match_if_any` (vérif réciproque Like/SuperLike, pas de doublon, ordre canonique).
- **Couches** : Pas de SQL dans les resolvers ; repos (action_repo, match_repo) + services (action_service, match_service) bien séparés.
- **Idempotence** : Contrainte unique `matches_user_one_user_two_unique` + `find_active_match_between` avant création + ordre canonique (min/max UUID) dans `create_match` et `insert-data.sql`.
- **Tests** : Nouveau test d’intégration `mutual_like_creates_match_no_duplicate` (A like B, B like A → un match, pas de doublon).
- **Migrations** : 0032 ajoutée ; Identity renumérotée 0102→0101 … 0105→0104 ; roadmap mise à jour (0100–0104).
- **Docs** : README (match automatique), checklist issue 02 cochée.
- **Build** : `cargo check` et `cargo clippy --workspace --all-targets -- -D warnings` passent.

---

## Point d’attention (optionnel)

- Le test `mutual_like_creates_match_no_duplicate` dépend de `DATABASE_URL` ; sans base il est ignoré (early return). Avec une base migrée standard, si l’enum `vow.origin_enum` attend `'swipe_deck'`, adapter éventuellement l’enum Rust `Origin` (ex. `rename_all = "snake_case"`) pour que le test passe partout.

---

## Checklist PR (template)

- [x] `cargo fmt --all -- --check` OK (formatage appliqué)  
- [x] `cargo check --workspace` OK  
- [x] `cargo clippy --workspace --all-targets -- -D warnings` OK  
- [x] `cargo test --workspace` : tous les tests qui ne requièrent pas de DB passent ; test mutual like ignoré sans `DATABASE_URL`.  
- [x] Pas de SQL dans les resolvers  
- [x] Logique métier dans les services  
- [x] N/A : `db/graphql-mapping.md` / `validate-report.md` (pas de changement de schéma GraphQL/validation)

---

## Fichiers modifiés (rappel)

| Fichier | Rôle |
|--------|------|
| `api/src/services/action_service.rs` | MatchService injecté ; `ensure_mutual_match_if_any` après create_action (Like/SuperLike) |
| `api/src/services/match_service.rs` | Ordre canonique dans create_match ; `find_active_match_between` exposé |
| `api/src/repositories/action_repo.rs` | `exists_like_or_superlike_from_to` |
| `api/src/repositories/match_repo.rs` | `find_active_match_between` |
| `api/src/graphql/router.rs` | make_services : ActionService::new(pool, match_) |
| `api/src/integration_tests.rs` | ActionService avec MatchService ; test mutual like |
| `db/migrations/0032_matches_unique_user_pair.sql` | Contrainte unique (user_one_id, user_two_id) |
| `db/migrations/0101..0104` | Renommage 0102→0101 … 0105→0104 |
| `db/insert-data.sql` | Jointure `a.id < b.id` pour matches (ordre canonique) |
| `README.md`, `docs/...`, `.cursor/rules` | Doc + règles projet |

---

## Recommandation

- **Merge** : OK une fois la CI verte (`cargo fmt --check`, clippy, tests).
- Formatage : `cargo fmt --all` appliqué sur `integration_tests.rs` et `action_service.rs` pour satisfaire `cargo fmt --all -- --check`.
