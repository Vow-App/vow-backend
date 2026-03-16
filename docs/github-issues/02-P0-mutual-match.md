---
title: "[P0] Création automatique du match (like mutuel)"
labels: "priority:P0,epic:matching,backend"
epic: "#18"
---

**Epic:** #18 [Epic] MVP Produit — Discovery & Matching (P0)

## Contexte

Un match n’est créé aujourd’hui que via la mutation manuelle `createMatch`. Il n’existe pas de logique « si A like B et B a déjà liké A → créer le match » dans l’API. C’est le **cœur métier** du produit « application de rencontre ».

## User story

**En tant qu’** utilisateur qui vient de liker quelqu’un qui m’a déjà liké,  
**je veux** qu’un match soit créé automatiquement entre nous deux,  
**afin de** pouvoir accéder à la conversation (messages) sans action supplémentaire.

## Règles métier

- Lors de la création d’une action de type **Like** ou **SuperLike** par `actor_id` vers `target_id` :
  - Vérifier s’il existe déjà une action de type Like ou SuperLike de `target_id` vers `actor_id` (réciproque).
  - Si oui : créer un match entre `actor_id` et `target_id` (ordre user_one_id / user_two_id déterministe, ex. tri par UUID).
- **Éviter les doublons** : avant de créer le match, vérifier qu’il n’existe pas déjà un match actif (non soft-deleted) entre les deux utilisateurs.
- **Idempotence** : contrainte unique ou vérification pour éviter un doublon si la création est appelée deux fois.

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Où** | Dans `api/src/services/action_service.rs` (ou service dédié appelé depuis action_service). |
| **Flux** | Après `action_repo::create(...)` réussi, si `action_type` est Like ou SuperLike → appeler `ensure_mutual_match_if_any(pool, actor_id, target_id)` : (1) existe-t-il une action target_id → actor_id, type Like ou SuperLike ? (2) si oui, existe-t-il déjà un match ? (3) si non, `match_service.create_match(actor_id, target_id, score)`. |
| **Base** | Envisager une contrainte unique sur (user_one_id, user_two_id) sur `vow.matches` (ordre canonique) pour éviter doublons au niveau DB. |
| **Règle** | Pas de SQL dans les resolvers ; toute la logique dans le service. |

## Livrables (checklist)

- [x] Logique « mutual like → create_match » dans ActionService (ou MutualMatchService) après create_action.
- [x] Gestion des doublons (vérification existence match avant création).
- [x] Contrainte ou vérification en base pour idempotence.
- [x] Tests : scénario A like B, puis B like A → un match existe et est retournable via `matches_for_user` pour A et B. Aucun doublon.

## Critères d’acceptation

- [x] Lorsque deux utilisateurs se likent mutuellement (dans un ordre quelconque), un match est créé automatiquement.
- [x] Les deux utilisateurs peuvent accéder à la conversation (`messages_for_match`).
- [x] Aucun doublon de match n’est créé (idempotence).

## Références

- Roadmap : § 5.2
- Fichiers : `api/src/services/action_service.rs`, `api/src/services/match_service.rs`, `api/src/repositories/action_repo.rs`, `api/src/repositories/match_repo.rs`
