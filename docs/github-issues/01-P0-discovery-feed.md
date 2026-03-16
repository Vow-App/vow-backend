---
title: "[P0] Discovery feed — Query candidats deck (swipe)"
labels: "priority:P0,epic:discovery,backend"
epic: "#18"
---

**Epic:** #18 [Epic] MVP Produit — Discovery & Matching (P0)

## Contexte

Aucune query ne renvoie aujourd’hui la liste des profils à afficher dans le deck (candidats à swiper). Le client ne peut pas alimenter l’écran principal sans cette API. C’est un **blocant produit** pour le MVP.

## User story

**En tant qu’** utilisateur connecté,  
**je veux** recevoir une liste paginée de profils candidats au swipe,  
**afin de** pouvoir liker/passer sur des profils sans voir les personnes déjà traitées ou bloquées, et en respectant mes préférences (âge, distance, orientation).

## Règles métier

- Exclure les utilisateurs déjà **likés** ou **passés** par l’utilisateur courant (`vow.actions` : actor_id = current_user, target_id = candidat, action_type in ('like','pass')).
- Exclure les utilisateurs **bloqués** : `is_blocked(current_user, candidat)` ET `is_blocked(candidat, current_user)` (ne pas afficher quelqu’un qui nous a bloqués).
- Appliquer les **préférences** `vow.discovery_filters` : min_age, max_age, max_distance, interested_in (compatibilité avec le genre/orientation du profil candidat).
- Utiliser la **localisation** : si `vow.users.location` (geography) et `discovery_filters.max_distance` sont renseignés, filtrer par distance (PostGIS : ST_DWithin ou calcul de distance).
- Exclure les comptes **supprimés ou bannis** : `users.is_deleted = false`, `account_status = 'activated'`.
- **Ordonnancement** : par défaut par récence (created_at du profil ou last active) ; possibilité future de score (algorithme de recommandation).
- **Pagination** : curseur ou offset + limit (ex. limit 20 par requête).

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Nouveau repository** | `api/src/repositories/discovery_repo.rs` — fonction `get_candidates_for_user(pool, user_id, filters, limit, cursor) -> Result<Vec<CandidateRow>>`. Requête SQL : jointure users + profiles + discovery_filters (current user), NOT EXISTS pour exclure actions (like/pass) et blocages, filtre âge, filtre distance (PostGIS), `users.is_deleted = false`, `account_status = 'activated'`. |
| **Nouveau service** | `api/src/services/discovery_service.rs` — méthode `get_candidates(user_id, limit, after?)` : charge discovery_filters du user, appelle discovery_repo ; optionnellement appliquer quotas (daily_quotas). |
| **GraphQL** | Nouvelle query `discoveryCandidates(limit: Int, after: String): DiscoveryConnection` (ou `swipeDeck(limit: Int): [Profile!]!`). Resolver appelle DiscoveryService ; vérifier `ctx.current_user_id`. |
| **REST (optionnel)** | `GET /users/me/discovery?limit=20&after=<cursor>`. |

## Livrables (checklist)

- [ ] Migration si besoin (index composite sur `actions` pour (actor_id, target_id, action_type) pour performance).
- [ ] `discovery_repo.rs` + requête SQL documentée.
- [ ] `discovery_service.rs` + intégration discovery_filters et is_blocked.
- [ ] Query GraphQL `discoveryCandidates` (ou nom choisi) + type DiscoveryConnection / Profile.
- [ ] Tests unitaires (repo avec données de test) et test d’intégration (query avec JWT).

## Critères d’acceptation

- [ ] En tant qu’utilisateur connecté, je reçois une liste de profils que je n’ai pas encore likés ni passés.
- [ ] La liste respecte mes préférences (âge, distance, interested_in).
- [ ] Aucun utilisateur bloqué (dans les deux sens) n’apparaît.
- [ ] La liste est paginée (limit + cursor ou offset).

## Références

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` § 5.1
- Tables : `vow.users`, `vow.profiles`, `vow.discovery_filters`, `vow.actions`
- Fichiers : `api/src/repositories/`, `api/src/services/`, `api/src/graphql/`
