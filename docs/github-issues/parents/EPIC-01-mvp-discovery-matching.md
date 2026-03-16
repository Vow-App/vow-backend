---
title: "[Epic] MVP Produit — Discovery & Matching (P0)"
labels: "epic,P0,backend"
---

## Objectif de l'Epic

Rendre possible le **cycle cœur** de l’application de rencontre : un utilisateur connecté voit un **deck de profils** à swiper (discovery feed) et, en cas de **like mutuel**, un **match** est créé automatiquement pour ouvrir la conversation. Sans cette epic, le produit ne peut pas être démontré (inscription → profil → swipe → match → message).

## Périmètre

| Sous-tâche | Issue | Description |
|------------|-------|-------------|
| - [ ] | #9 | **[P0] Discovery feed** — Query candidats deck (swipe) : API pour alimenter le deck (exclusion déjà likés/passés/bloqués, filtres âge/distance/orientation, pagination). |
| - [ ] | #10 | **[P0] Création automatique du match (like mutuel)** : lorsqu’un utilisateur like quelqu’un qui l’a déjà liké, création automatique du match côté backend. |

## Critères de succès (Epic)

- Un utilisateur connecté peut appeler une query (ex. `discoveryCandidates`) et recevoir une liste paginée de profils candidats au swipe, conformes à ses préférences.
- Lorsque deux utilisateurs se likent mutuellement, un match est créé automatiquement et les deux peuvent accéder à la conversation (`matches_for_user`, `messages_for_match`).
- Démo bout en bout possible : **inscription → profil → swipe → match → envoi de message**.

## Référence

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` — § 5.1, 5.2 ; Phase 1 (MVP produit).
