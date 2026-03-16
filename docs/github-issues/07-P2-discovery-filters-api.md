---
title: "[P2] API Discovery filters (préférences deck)"
labels: "priority:P2,epic:discovery,backend"
epic: "#22"
---

**Epic:** #22 [Epic] Complétude API — Préférences & Blocage (P2)

## Contexte

Les discovery filters sont déjà en base (`vow.discovery_filters`) et en repo. Ils ne sont pas exposés de façon dédiée pour l’écran Préférences (âge, distance, interested_in). Le client a besoin de les lire et de les mettre à jour.

## User story

**En tant qu’** utilisateur,  
**je veux** consulter et modifier mes préférences de discovery (âge min/max, distance max, orientation),  
**afin de** personnaliser le deck de profils qui m’est proposé.

## Règles métier

- Exposer une **query** pour récupérer les discovery filters de l’utilisateur connecté.
- Exposer une **mutation** pour mettre à jour (upsert) ces préférences.
- Les champs existants en base : min_age, max_age, max_distance, interested_in (et cohérence avec le schéma `vow.discovery_filters`).

## Spécification technique

- **GraphQL** : query `myDiscoveryFilters` (retourne le bloc discovery_filters du current user). Mutation `updateMyDiscoveryFilters` (ou upsert) avec arguments : min_age, max_age, max_distance, interested_in.
- **REST (optionnel)** : `GET /users/me/discovery-filters`, `PUT /users/me/discovery-filters`.
- Réutiliser le repo et le service existants (profile_repo / profile_service ou dédié) ; pas de nouvelle table.

## Livrables (checklist)

- [ ] Query GraphQL `myDiscoveryFilters`.
- [ ] Mutation GraphQL `updateMyDiscoveryFilters` (ou équivalent).
- [ ] Tests et documentation.

## Critères d’acceptation

- [ ] L’utilisateur connecté peut récupérer ses préférences discovery via l’API.
- [ ] L’utilisateur connecté peut les mettre à jour ; les nouvelles valeurs sont prises en compte pour le discovery feed.

## Références

- Roadmap : § 5.7 (points secondaires)
- Tables : `vow.discovery_filters` ; repo existant dans `profile_repo` / discovery_filters.
