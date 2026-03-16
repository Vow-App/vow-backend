---
title: "[P2] API Block / Unblock (blockUser, unblockUser, blockedUsers)"
labels: "priority:P2,epic:safety,backend"
epic: "#22"
---

**Epic:** #22 [Epic] Complétude API — Préférences & Blocage (P2)

## Contexte

Le blocage est géré en backend via une action de type `block` (`vow.actions`) et `is_blocked` est utilisé (ex. dans ActionService). Il manque une API explicite pour bloquer/débloquer un utilisateur et lister les utilisateurs bloqués, ce dont le client a besoin pour l’écran « Paramètres / Bloqués ».

## User story

**En tant qu’** utilisateur,  
**je veux** bloquer ou débloquer un utilisateur et voir la liste des personnes que j’ai bloquées,  
**afin de** gérer ma sécurité et mon confort d’utilisation.

## Règles métier

- **blockUser(targetId)** : crée une action de type `block` (actor_id = current_user, target_id = targetId). Si une action block existe déjà, idempotence (pas d’erreur).
- **unblockUser(targetId)** : suppression ou soft-delete de l’action block entre current_user et targetId.
- **blockedUsers** : liste des utilisateurs pour lesquels current_user a une action block (query paginée).

## Spécification technique

- **GraphQL** : mutation `blockUser(targetId: UUID)`, mutation `unblockUser(targetId: UUID)`, query `blockedUsers(limit, after)` (ou équivalent).
- **REST (optionnel)** : `POST /users/me/block/{targetId}`, `DELETE /users/me/block/{targetId}`, `GET /users/me/blocked`.
- Réutiliser `action_repo` / `action_service` pour create/delete ; ajouter une requête pour lister les target_id des actions de type block pour un actor_id donné (avec jointure user si besoin pour retourner des profils).

## Livrables (checklist)

- [ ] Mutation `blockUser(targetId)`.
- [ ] Mutation `unblockUser(targetId)`.
- [ ] Query `blockedUsers` (liste paginée).
- [ ] Tests et documentation.

## Critères d’acceptation

- [ ] Bloquer un utilisateur empêche qu’il apparaisse dans mon deck et réciproquement (déjà assuré par discovery + is_blocked ; vérifier cohérence).
- [ ] Débloquer retire cette restriction.
- [ ] La liste des utilisateurs bloqués est accessible et correcte.

## Références

- Roadmap : § 5.7
- Table : `vow.actions` (action_type = 'block'). `support_repo::is_blocked`, `ActionService::create_action`.
