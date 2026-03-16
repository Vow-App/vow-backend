---
title: "[Epic] Complétude API — Préférences & Blocage (P2)"
labels: "epic,P2,backend"
---

## Objectif de l'Epic

Compléter l’API pour les écrans **Préférences** (discovery filters) et **Paramètres / Bloqués** : lecture et mise à jour des préférences de discovery, blocage/déblocage d’utilisateurs et liste des utilisateurs bloqués. Donne au client tout le nécessaire pour une UX cohérente.

## Périmètre

| Sous-tâche | Issue | Description |
|------------|-------|-------------|
| - [ ] | #15 | **[P2] API Discovery filters (préférences deck)** : query myDiscoveryFilters, mutation updateMyDiscoveryFilters (âge, distance, interested_in). |
| - [ ] | #16 | **[P2] API Block / Unblock (blockUser, unblockUser, blockedUsers)** : mutations blockUser / unblockUser, query blockedUsers (liste paginée). |

## Critères de succès (Epic)

- L’utilisateur connecté peut récupérer et mettre à jour ses préférences discovery via l’API ; les nouvelles valeurs sont prises en compte pour le discovery feed.
- Bloquer/débloquer un utilisateur et consulter la liste des utilisateurs bloqués fonctionnent via l’API.

## Référence

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` — § 5.7 (points secondaires).
