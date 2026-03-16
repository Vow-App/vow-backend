# VOW Backend — Roadmap pour une application de rencontre 100 % opérationnelle

**Document d’audit, de spécification et de roadmap**  
Ce fichier décrit l’état actuel du backend VOW, les écarts à combler et les livrables détaillés pour atteindre une application de rencontre pleinement opérationnelle (discovery, matching automatique, messagerie temps réel, notifications, modération, paiements).

---

## Table des matières

1. [Résumé exécutif](#1-résumé-exécutif)
2. [Glossaire](#2-glossaire)
3. [Vue d’ensemble technique](#3-vue-densemble-technique)
4. [État actuel détaillé](#4-état-actuel-détaillé)
5. [Écarts et livrables (roadmap)](#5-écarts-et-livrables-roadmap)
6. [Synthèse des priorités et efforts](#6-synthèse-des-priorités-et-efforts)
7. [Plan de déploiement en phases](#7-plan-de-déploiement-en-phases)
8. [Schéma base de données (référence)](#8-schéma-base-de-données-référence)
9. [API existante (référence)](#9-api-existante-référence)
10. [Critères d’acceptation et scénarios de test](#10-critères-dacceptation-et-scénarios-de-test)
11. [Risques et dépendances](#11-risques-et-dépendances)
12. [Références des fichiers du projet](#12-références-des-fichiers-du-projet)

---

## 1. Résumé exécutif

- **Objectif** : Rendre le backend VOW 100 % opérationnel pour une application de rencontre (type Tinder/Bumble/Hinge).
- **Stack** : Rust, Axum, Tokio, SQLx (PostgreSQL), Redis, async-graphql. Microservices Identity (port 8080), notification, subscription.
- **Déjà en place** : Authentification (signup/login/JWT), utilisateurs, profils, discovery_filters en base, actions (like/pass/block/report), matches (création manuelle), messagerie (CRUD + pagination), médias, abonnements (lecture), top picks, blocage via actions.
- **Manques critiques (P0)** : (1) **Discovery feed** — aucune query ne renvoie les candidats à swiper ; (2) **Match automatique** — pas de création de match lorsque deux utilisateurs se likent mutuellement.
- **Manques importants (P1)** : Messagerie temps réel (WebSocket), notifications (stockage + push), workflow de modération (reports traités, sanctions).
- **Manques secondaires (P2)** : Paiements Stripe (webhook + activation abo), API discovery filters et block/unblock cohérents, quotas appliqués aux likes.

Une fois les P0 et P1 livrés, le produit permet un cycle complet : inscription → profil → discovery → swipe → match → chat temps réel → notifications, avec modération et monétisation en P2.

---

## 2. Glossaire

| Terme | Définition |
|-------|------------|
| **Deck / feed** | Liste des profils proposés à l’utilisateur pour swiper (like/pass). |
| **Discovery** | Domaine fonctionnel : candidats au swipe, filtres (âge, distance, orientation). |
| **Like mutuel** | Situation où A a liké B et B a liké A → doit créer un match. |
| **Match** | Relation explicite entre deux utilisateurs (après like mutuel ou création manuelle), permettant la messagerie. |
| **Action** | Enregistrement d’un swipe : like, pass, super_like, block, report, etc. (table `vow.actions`). |
| **Identity** | Microservice d’authentification (signup, login, refresh, JWT, Redis). |
| **API** | Crate principale : GraphQL + REST, auth JWT, services, repositories. |

---

## 3. Vue d’ensemble technique

### 3.1 Architecture cible

```
┌─────────────────┐     ┌──────────────────────────────────────────────────────────┐
│  Client (App)   │────│  API principale (GraphQL + REST)                       │
└─────────────────┘     │  - Auth JWT → current_user_id                         │
                        │  - Resolvers → Services → Repositories → PostgreSQL   │
                        └──────────────────────────────────────────────────────────┘
                                         │
         ┌───────────────────────────────┼───────────────────────────────┐
         │                               │                               │
         ▼                               ▼                               ▼
┌─────────────────┐             ┌─────────────────┐             ┌─────────────────┐
│ Identity :8080  │             │ PostgreSQL      │             │ Redis           │
│ Signup, Login,  │             │ vow.* +         │             │ Sessions,       │
│ Refresh, JWT    │             │ identity.*      │             │ Révocation      │
└─────────────────┘             └─────────────────┘             └─────────────────┘
```

### 3.2 Couches de l’API (règles)

- **Domain** : Types métier alignés sur le schéma PostgreSQL (User, Profile, Match, Message, Action, etc.).
- **Repositories** : Uniquement SQL (SQLx compile-time), pas de logique métier.
- **Services** : Toute la logique métier, orchestration, validation, transactions.
- **GraphQL / REST** : Resolvers et handlers appellent uniquement les services ; jamais de SQL direct.

### 3.3 Workspace Cargo

| Crate / Dossier | Rôle |
|-----------------|------|
| **api** | Binaire principal : GraphQL, REST, auth JWT, state partagé. |
| **crates/common** | Pool PostgreSQL, Redis, JWT, erreurs, HTTP, métriques. |
| **services/identity** | Authentification (signup, login, refresh, logout, sessions). |
| **services/notification** | Actuellement placeholder ; à développer (notifications + push). |
| **services/subscription** | Actuellement placeholder ; optionnel si paiements dans l’API. |

---

## 4. État actuel détaillé

### 4.1 Authentification (Identity)

| Élément | Détail |
|--------|--------|
| **Service** | `services/identity` (port 8080). |
| **Routes** | `POST /auth/signup`, login, refresh, logout (voir `services/identity/src/main.rs`). |
| **Fonctionnalités** | Signup (insert `vow.users` + JWT), login, refresh token, logout, sessions en Redis, révocation. JWT (RSA), JWKS, Argon2, rate limiting sur signup. |
| **Config** | `IdentityConfig::from_env()` : DATABASE_URL, REDIS_URL, JWT keys, TTL, argon2 salt, refresh pepper. |
| **Fichiers clés** | `services/identity/src/main.rs`, `config.rs`, `auth.rs`, `middleware.rs`, `security.rs`. |
| **Schéma** | `identity.sessions`, `identity.refresh_tokens`, `identity.login_attempts`, `identity.idempotency_keys` (migrations 0100–0104). |

### 4.2 Utilisateurs

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/user.rs` (User : id, email, phone_number, is_verified, account_status, location, is_deleted, created_at, updated_at). |
| **Repo** | `api/src/repositories/user_repo.rs` : get by id, get_users_by_ids. |
| **Service** | `api/src/services/user_service.rs` : get_user, get_users, update_email, update_phone_number, update_location, clear_email, clear_phone_number, clear_location. |
| **GraphQL** | Query : `me`, `user(id)`. Mutations : `update_my_email`, `update_my_phone_number`, `update_my_location`, `clear_my_*`. |
| **REST** | `GET /users/{id}`. |
| **Table** | `vow.users` (email, phone_number, location geography SRID 4326, account_status, etc.). |

### 4.3 Profils

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/profile.rs` + types liés (habits, lifestyle_preferences, discovery_filters, app_settings). |
| **Repo** | `api/src/repositories/profile_repo.rs` : profil, habits, discovery_filters, app_settings. |
| **Service** | `api/src/services/profile_service.rs` : get_profile, upsert_profile, delete_profile. |
| **GraphQL** | Query : `profile(user_id)`. Mutations : `upsert_profile`, `delete_profile`. |
| **REST** | `GET /users/{id}/profile`. |
| **Tables** | `vow.profiles`, `vow.discovery_filters` (min_age, max_age, max_distance, interested_in), `vow.habits`, `vow.lifestyle_preferences`, `vow.app_settings`. |

### 4.4 Actions (swipe)

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/action.rs`, `domain/enums.rs` : ActionType (like, pass, super_like, super_message, revert, delete, report, block), Origin (swipe_deck, explore, top_picks). |
| **Repo** | `api/src/repositories/action_repo.rs` : get_action_by_id, create, delete_action (by id + actor_id). |
| **Service** | `api/src/services/action_service.rs` : create_action (vérifie is_blocked avant création), get_action, delete_action, is_blocked. |
| **GraphQL** | Mutation : `create_action(actor_id, target_id, action_type, origin)`. Query : `action(id)`. |
| **Table** | `vow.actions` (actor_id, target_id, action_type, origin, metadata, created_at). Index sur actor_id, target_id, action_type, origin. |

### 4.5 Matches

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/match_.rs` (Match : user_one_id, user_two_id, match_score, deleted_by, etc.). |
| **Repo** | `api/src/repositories/match_repo.rs` : get_match_by_id, get_matches_by_ids, get_matches_for_user (pagination curseur), create_match, soft_delete_match. |
| **Service** | `api/src/services/match_service.rs` : get_match, get_matches, get_matches_for_user, create_match, soft_delete_match. |
| **GraphQL** | Query : `match_(id)`, `matches_for_user(user_id, first, after)`. Mutations : `create_match`, `delete_match`. |
| **REST** | `GET /matches/{id}`, `GET /users/{id}/matches?limit=&cursor=`. |
| **Note** | Création de match **uniquement manuelle** (createMatch avec user_one_id, user_two_id). Aucune création automatique sur like mutuel. |

### 4.6 Messagerie

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/message.rs` (Message, réactions). |
| **Repo** | `api/src/repositories/message_repo.rs` : get by id, get pour un match (pagination curseur), insert, update, delete, réactions. |
| **Service** | `api/src/services/message_service.rs` : send_message, edit_message, add_reaction, delete_message, get_messages_for_match. |
| **GraphQL** | Query : `message(id)`, `messages_for_match(match_id, first, after)`. Mutations : `send_message`, `edit_message`, `add_reaction`, `delete_message`. |
| **REST** | `GET /matches/{id}/messages?limit=&cursor=`. |
| **Tables** | `vow.messages`, `vow.message_reactions`. Pas de WebSocket dans le code actuel. |

### 4.7 Médias

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/media.rs` (user_id, url, media_type, blur_rate, position, etc.). |
| **Repo** | `api/src/repositories/media_repo.rs` : get by id, get for user, add, delete. |
| **Service** | `api/src/services/media_service.rs` : add_media, delete_media, get_media_for_user. |
| **GraphQL** | Query : `media(id)`, `media_for_user(user_id)`. Mutations : `add_media`, `delete_media`. |
| **REST** | `GET /users/{id}/media`, `GET /media/{id}`. |

### 4.8 Abonnements

| Élément | Détail |
|--------|--------|
| **Domain** | `api/src/domain/subscription.rs` (user_id, tier, status, expires_at, etc.). |
| **Repo** | `api/src/repositories/subscription_repo.rs` : get by id, get active by user, get by ids, delete. |
| **Service** | `api/src/services/subscription_service.rs` : get_subscription, get_active_for_user, delete_subscription. |
| **GraphQL** | Query : `subscription(id)`, `active_subscription_for_user(user_id)`. Mutation : `delete_subscription`. |
| **REST** | `GET /subscriptions/{id}`, `GET /users/{id}/subscription`. |
| **Note** | Aucune intégration Stripe : pas de webhook ni de création de session de paiement. |

### 4.9 Support / divers

| Élément | Détail |
|--------|--------|
| **Top Picks** | `support_repo::get_top_picks_for_user`, query GraphQL `top_picks_for_user(user_id, limit)`. Table `vow.top_picks`. |
| **Block** | `support_repo::is_blocked(user_id, target_id)` basé sur `vow.actions` (action_type = 'block'). Utilisé dans `ActionService::create_action`. |
| **Blocked contacts** | Table `vow.blocked_contacts` (user_id, phone_hash) — blocage par numéro ; distinct du block utilisateur via actions. |
| **Quotas / wallets** | Tables `vow.daily_quotas`, `vow.user_wallets` ; repo expose get. Logique métier (limite de likes/jour) à brancher si pas déjà fait. |
| **REST** | Voir `api/src/rest.rs` pour l’ensemble des routes (users, profile, matches, messages, media, subscriptions, top_picks, etc.). |

### 4.10 Infra et qualité

- **Auth API** : JWT Bearer dans l’API principale ; extraction `current_user_id` dans le contexte GraphQL (voir `api/src/auth.rs`).
- **Erreurs** : `AppError` dans `api/src/error.rs` (Validation, Unauthorized, NotFound, Conflict, QuotaExceeded, Blocked, Internal).
- **DataLoaders** : UserLoader, ProfileLoader, MatchLoader, MessageLoader, MediaLoader, SubscriptionLoader (évitement N+1).
- **Migrations** : `db/migrations/` (schéma vow + identity, voir section 8).
- **Tests** : `api/src/integration_tests.rs`, `api/src/test_helpers.rs`, tests dans rest.rs et graphql mutations.
- **CI** : Format, clippy, tests, Trivy, Gitleaks, build Docker (voir `.github/workflows/ci.yml`).

---

## 5. Écarts et livrables (roadmap)

### 5.1 Discovery / feed (deck de swipe) — priorité P0

**Constat**  
Aucune query ne renvoie la liste des profils à afficher dans le deck (candidats à swiper). Le client ne peut pas alimenter l’écran principal sans cette API.

**Règles métier à implémenter**

- Exclure les utilisateurs déjà likés ou passés par l’utilisateur courant (requête sur `vow.actions` : actor_id = current_user, target_id = candidat, action_type in ('like','pass')).
- Exclure les utilisateurs bloqués : `is_blocked(current_user, candidat)` et `is_blocked(candidat, current_user)` (éviter d’afficher quelqu’un qui nous a bloqués).
- Appliquer les préférences `vow.discovery_filters` : min_age, max_age, max_distance, interested_in (et compatibilité avec le genre/orientation du profil candidat).
- Utiliser la localisation : si `vow.users.location` (geography) et `discovery_filters.max_distance` sont renseignés, filtrer par distance (PostGIS : ST_DWithin ou calcul de distance).
- Exclure les comptes supprimés ou bannis : `users.is_deleted = false`, `account_status = 'activated'`.
- Ordonnancement : par défaut par récence (created_at du profil ou last active) ; plus tard possibilité de score (algorithme de recommandation).
- Pagination : curseur ou offset + limit (ex. limit 20 par requête).

**Spécification technique proposée**

- **Nouveau repository** : `api/src/repositories/discovery_repo.rs`
  - Fonction du type : `get_candidates_for_user(pool, user_id, filters, limit, cursor) -> Result<Vec<CandidateRow>>`.
  - Requête SQL : jointure users + profiles + discovery_filters (pour current user), sous-requête ou NOT EXISTS pour exclure les actions (like/pass) et les blocages, filtre âge (date de naissance si disponible ou âge stocké), filtre distance (PostGIS), `users.is_deleted = false`, `account_status = 'activated'`.
- **Nouveau service** : `api/src/services/discovery_service.rs`
  - Méthode `get_candidates(user_id, limit, after?)` : charge discovery_filters du user, appelle discovery_repo, applique éventuellement quotas (daily_quotas) pour limiter le nombre de candidats par jour si produit le demande.
- **GraphQL** : nouvelle query `discoveryCandidates(limit: Int, after: String): DiscoveryConnection` (ou `swipeDeck(limit: Int): [Profile!]!`). Resolver appelle DiscoveryService ; vérifier `ctx.current_user_id`.
- **REST** (optionnel) : `GET /users/me/discovery?limit=20&after=<cursor>`.

**Livrables**

- [ ] Migration si besoin (index composite sur actions pour (actor_id, target_id, action_type) pour performance).
- [ ] `discovery_repo.rs` + requête SQL documentée.
- [ ] `discovery_service.rs` + intégration discovery_filters et is_blocked.
- [ ] Query GraphQL `discoveryCandidates` (ou nom choisi) + type DiscoveryConnection / Profile.
- [ ] Tests unitaires (repo avec données de test) et test d’intégration (query avec JWT).

**Critères d’acceptation**

- En tant qu’utilisateur connecté, je reçois une liste de profils que je n’ai pas encore likés ni passés, qui respectent mes préférences (âge, distance, interested_in), et qui ne sont pas bloqués.
- La liste est paginée (limit + cursor ou offset).

---

### 5.2 Création automatique du match (like mutuel) — priorité P0

**Constat**  
Un match n’est créé que via la mutation `createMatch`. Il n’existe pas de logique “si A like B et B a déjà liké A → créer le match” dans l’API.

**Règles métier à implémenter**

- Lors de la création d’une action de type `Like` (ou `SuperLike`) par un `actor_id` vers un `target_id` :
  - Vérifier s’il existe déjà une action de type `Like` ou `SuperLike` de `target_id` vers `actor_id` (réciproque).
  - Si oui : créer un match entre `actor_id` et `target_id` (ordre user_one_id / user_two_id à définir de façon déterministe, ex. tri par UUID).
- Éviter les doublons : avant de créer le match, vérifier qu’il n’existe pas déjà un match actif (non soft-deleted) entre les deux utilisateurs ; sinon ne pas recréer.
- Idempotence : si pour une raison quelconque la création de match est appelée deux fois, la contrainte unique ou la vérification doit éviter un doublon.

**Spécification technique proposée**

- **Dans** `api/src/services/action_service.rs` (ou service dédié appelé depuis action_service) :
  - Après `action_repo::create(...)` réussi, si `action_type` est `Like` ou `SuperLike` :
    - Appeler une fonction du type `ensure_mutual_match_if_any(pool, actor_id, target_id)` :
      - Requête : existe-t-il une action (target_id → actor_id, type Like ou SuperLike) ?
      - Si oui : vérifier qu’il n’existe pas déjà un match entre actor_id et target_id (match_repo ou match_service).
      - Si non : appeler `match_service.create_match(actor_id, target_id, score)` (score optionnel, ex. 1.0).
  - Pas de SQL dans les resolvers ; toute la logique dans le service.
- **Contrainte en base** : envisager une contrainte unique sur (user_one_id, user_two_id) sur `vow.matches` (avec ordre canonique) pour éviter doublons au niveau DB.

**Livrables**

- [ ] Logique “mutual like → create_match” dans ActionService (ou MutualMatchService) après create_action.
- [ ] Gestion des doublons (vérification existence match avant création).
- [ ] Tests : scénario A like B, puis B like A → un match existe et est retournable via matches_for_user pour A et B.

**Critères d’acceptation**

- Lorsque deux utilisateurs se likent mutuellement (dans un ordre quelconque), un match est créé automatiquement et les deux peuvent accéder à la conversation (messages_for_match).

---

### 5.3 Messagerie temps réel (WebSocket) — priorité P1

**Constat**  
Le README mentionne un chat temps réel avec WebSocket, mais l’API ne propose que des requêtes GraphQL/REST. Aucun WebSocket dans le code.

**Règles métier à implémenter**

- Connexion WebSocket authentifiée (JWT) : l’utilisateur ne peut recevoir/envoyer que pour ses propres matches.
- Rooms par `match_id` : chaque canal correspond à un match ; seuls les deux participants peuvent être dans la room.
- Après persistance d’un message (mutation GraphQL existante ou handler WS), broadcast du message à toutes les connexions actives des deux participants pour ce match_id.
- Optionnel : indicateurs “typing”, “vu”, présence en ligne (heartbeat).

**Spécification technique proposée**

- **Choix d’implémentation** : soit extension de l’API Axum (axum avec WebSocket), soit service dédié (messaging-websocket) qui s’appuie sur la même base et le même état (Redis pub/sub pour multi-instances).
- **Auth** : JWT passé en query string ou dans un premier message ; validation et association connection → user_id.
- **Protocole** : JSON frames, ex. `{ "type": "message", "match_id": "...", "body": "..." }` pour envoi ; `{ "type": "new_message", "message": { ... } }` pour réception. Ou réutilisation du format GraphQL subscription si le projet migre vers GraphQL subscriptions.
- **Persistance** : conserver l’envoi de message via la mutation GraphQL existante (send_message) pour une seule source de vérité ; le handler WebSocket peut soit appeler le MessageService soit uniquement faire le broadcast après réception d’un événement (pub/sub après écriture en base).

**Livrables**

- [ ] Endpoint WebSocket (ex. `WS /ws` ou `WS /graphql/ws`) avec authentification JWT.
- [ ] Gestion des rooms par match_id et broadcast des nouveaux messages aux bons clients.
- [ ] Documentation (connexion, format des frames, exemples).
- [ ] Tests : connexion avec JWT, envoi d’un message (via mutation ou WS), réception par l’autre participant.

**Critères d’acceptation**

- Un utilisateur connecté en WebSocket reçoit en temps réel les messages envoyés dans un match dont il fait partie, sans avoir à rafraîchir ou poller.

---

### 5.4 Notifications — priorité P1

**Constat**  
Le service `services/notification` existe mais se limite à une route “hello”. Pas de modèle de notifications (nouveau like, nouveau match, nouveau message), ni d’API de lecture ou d’envoi push.

**Règles métier à implémenter**

- Types de notifications : nouveau_match, nouveau_message, like_received (optionnel selon produit).
- Émission : après création de match (like mutuel), après envoi de message (pour l’autre participant).
- Stockage : table `user_notifications` (id, user_id, type, payload jsonb, read_at, created_at) avec index (user_id, read_at, created_at).
- API : liste paginée pour l’utilisateur connecté, mutation “mark as read” (une ou toutes).
- Push mobile : stocker les tokens FCM/APNs par utilisateur ; après création d’une notification, appeler un service d’envoi (FCM/APNs) pour notifier l’app mobile.

**Spécification technique proposée**

- **Migration** : création de `vow.user_notifications` (id uuid, user_id uuid, notification_type enum ou text, payload jsonb, read_at timestamptz, created_at timestamptz). Index user_id, (user_id, read_at, created_at).
- **Repo** : `notification_repo` (create, list_by_user avec pagination, mark_as_read, mark_all_as_read).
- **Service** : `NotificationService` (create, list, mark_read). Appelé depuis MatchService (après create_match) et MessageService (après send_message).
- **GraphQL** : query `myNotifications(limit, after)`, mutations `markNotificationRead(id)`, `markAllNotificationsRead`.
- **Push** : table `push_tokens` (user_id, token, platform, created_at) ; endpoint pour enregistrer/supprimer un token ; après create notification, job ou appel synchrone vers FCM/APNs (documentation et premier pas suffisant en P1).

**Livrables**

- [ ] Migration user_notifications (et optionnellement push_tokens).
- [ ] Repo + service de notifications.
- [ ] Branchement dans match_service et message_service.
- [ ] Queries/mutations GraphQL (et/ou REST).
- [ ] Documentation et, si possible, enregistrement de token + un appel FCM/APNs de test.

**Critères d’acceptation**

- Après un like mutuel, les deux utilisateurs ont une entrée “nouveau match” dans leur liste de notifications. Après un message, le destinataire a une entrée “nouveau message”. Les notifications sont marquables comme lues.

---

### 5.5 Modération (report / block) — priorité P1

**Constat**  
Le block est géré (action_type block + is_blocked). Le report existe (action_type report) mais il n’y a pas de workflow : liste des reports, traitement par un modérateur, sanctions (blocage, suspension).

**Règles métier à implémenter**

- Les reports sont soit des actions avec type report + metadata (reason, reported_user_id, etc.), soit une table dédiée `reports` (reporter_id, reported_id, reason, status, reviewed_at, reviewer_id).
- API modération (réservée admin/modérateur) : liste des reports (filtrés par statut), détail, mutation “traiter” (accept/reject). En cas d’acceptation : appliquer une sanction (ex. blocage du compte rapporté, ou incrément d’un compteur de reports acceptés).
- Règle métier : après X reports acceptés (ou gravité), désactiver le compte (account_status = banned ou champ is_suspended) et exposer cela dans l’API (AppError::Blocked ou champ user).

**Spécification technique proposée**

- **Option A** : réutiliser `vow.actions` avec action_type = report et metadata (reason, reported_user_id). Créer une vue ou une requête “reports” qui filtre actions par type report.
- **Option B** : table `vow.reports` (id, reporter_id, reported_id, reason, status enum, reviewed_at, reviewer_id, created_at). Migration + repo + service.
- **API** : query `reports(status?)` (protégée par rôle admin/modérateur), mutation `resolveReport(id, accept: Boolean)` qui met à jour le statut et applique la sanction si accept.
- **Intégration** : dans UserService ou au chargement user, vérifier account_status / is_suspended ; retourner Blocked ou champ approprié si le compte est banni.

**Livrables**

- [ ] Schéma reports (table ou usage explicite de actions + metadata).
- [ ] Endpoints ou resolvers modération : list reports, resolve report.
- [ ] Règles de sanction (ex. après N reports acceptés → ban) et intégration avec account_status / is_suspended.
- [ ] Tests et documentation.

**Critères d’acceptation**

- Un modérateur peut lister les reports, les marquer comme acceptés ou rejetés. Lorsqu’un report est accepté, une sanction configurable est appliquée (ex. blocage du compte rapporté).

---

### 5.6 Paiements (abonnements) — priorité P2

**Constat**  
Les abonnements sont modélisés en base et exposés en lecture/suppression. Aucune intégration Stripe : pas de webhook pour activer/prolonger l’abonnement, pas de création de session de paiement.

**Règles métier à implémenter**

- Webhook Stripe (ou équivalent) : sur événement “invoice.paid” ou “customer.subscription.updated”, créer ou mettre à jour une ligne dans `vow.subscriptions` (user_id, tier, status, expires_at). Vérifier la signature du webhook pour la sécurité.
- Idempotence : utiliser l’id Stripe (subscription_id ou invoice_id) pour éviter de créer deux fois le même abonnement.
- Route ou mutation pour créer une “checkout session” Stripe et renvoyer l’URL (ou client_secret) au client pour redirection vers le paiement.

**Spécification technique proposée**

- **Route POST** : `/webhooks/stripe` (ou dans un service dédié), vérification signature Stripe-Signature, parsing de l’événement, mise à jour de `vow.subscriptions` (et éventuellement `user_wallets`).
- **Mutation ou REST** : `createCheckoutSession(productId or priceId, successUrl, cancelUrl)` qui appelle l’API Stripe et retourne l’URL de la session.
- **Documentation** : configuration Stripe (clés, webhook secret), scénario de test avec Stripe CLI.

**Livrables**

- [ ] Route webhook Stripe + vérification signature.
- [ ] Mise à jour de vow.subscriptions depuis le webhook (création ou mise à jour selon événement).
- [ ] Endpoint ou mutation createCheckoutSession (ou équivalent).
- [ ] Documentation et tests (mock Stripe ou Stripe CLI).

**Critères d’acceptation**

- Un paiement réussi côté Stripe entraîne la création ou la mise à jour d’un abonnement actif en base pour l’utilisateur. Le client peut initier un checkout et être redirigé vers Stripe.

---

### 5.7 Points secondaires (P2)

- **Discovery filters** : déjà en base et en repo ; exposer une query `myDiscoveryFilters` et une mutation `updateMyDiscoveryFilters` (ou upsert) pour l’écran Préférences (âge, distance, interested_in).
- **Block / unblock** : exposer une mutation `blockUser(targetId)` (crée une action block) et `unblockUser(targetId)` (suppression ou soft-delete de l’action block) ; query `blockedUsers` pour lister les utilisateurs bloqués (ceux pour lesquels current_user a une action block).
- **Quotas** : vérifier que les actions like/super_like consomment un quota (daily_quotas) et refuser avec QuotaExceeded + message clair ; optionnellement query `myDailyQuota` pour afficher le nombre restant.
- **Identity ↔ API** : après signup Identity, l’utilisateur existe dans vow.users. S’assurer que upsert_profile et le flux de création de profil fonctionnent avec ce user_id et que les champs (email vérifié, etc.) restent cohérents.

---

## 6. Synthèse des priorités et efforts

| Priorité | Fonctionnalité | Effort estimé | Impact |
|----------|----------------|---------------|--------|
| P0 | Discovery feed (query candidats deck) | 2–4 j | Sans ça, pas de deck de swipe. |
| P0 | Like mutuel → création automatique du match | 1–2 j | Cœur du produit “match”. |
| P1 | WebSocket messagerie | 3–5 j | Expérience chat fluide. |
| P1 | Notifications (stockage + envoi + push) | 3–5 j | Rétention et engagement. |
| P1 | Modération (reports, sanctions) | 2–3 j | Confiance et sécurité. |
| P2 | Paiements (Stripe webhook + activation abo) | 2–4 j | Monétisation. |
| P2 | API discovery filters + block/unblock cohérents | ~1 j | Complétude produit. |

---

## 7. Plan de déploiement en phases

**Phase 1 — MVP produit (P0)**  
- Livrer : Discovery feed + like mutuel → match.  
- Vérifier : Identity, profils, actions, matches, messages (sans WS), médias.  
- Résultat : Démo “inscription → profil → swipe → match → envoi de message” possible.

**Phase 2 — Expérience (P1)**  
- Livrer : WebSocket messagerie, notifications (in-app + base push).  
- Résultat : App utilisable au quotidien avec chat fluide et alertes.

**Phase 3 — Sécurité et revenus (P2)**  
- Livrer : Modération (reports, sanctions), paiements (Stripe), API discovery filters + block/unblock, quotas.  
- Résultat : Produit “100 % opérationnel” pour une application de rencontre (sécurité, confiance, monétisation).

---

## 8. Schéma base de données (référence)

Tables principales du schéma `vow` (sans identity) :

| Table | Description |
|-------|-------------|
| `vow.users` | Utilisateurs (id, email, phone_number, location geography, account_status, is_deleted, …). |
| `vow.authentication` | Lien login / mot de passe (legacy ou complément Identity). |
| `vow.profiles` | Profils (user_id, display_name, gender, date_of_birth, country, …). |
| `vow.discovery_filters` | Préférences discovery (user_id, min_age, max_age, max_distance, interested_in). |
| `vow.actions` | Actions swipe (actor_id, target_id, action_type, origin, metadata). |
| `vow.matches` | Matches (user_one_id, user_two_id, match_score, deleted_by, …). |
| `vow.messages` | Messages (match_id, sender_id, body, content_type, sent_at, …). |
| `vow.message_reactions` | Réactions aux messages. |
| `vow.media` | Médias profil (user_id, url, type, blur_rate, position). |
| `vow.subscriptions` | Abonnements (user_id, tier, status, expires_at). |
| `vow.daily_quotas` | Quotas journaliers (user_id, …). |
| `vow.user_wallets` | Wallets (user_id, …). |
| `vow.top_picks` | Top picks (user_id, suggested_user_id, …). |
| `vow.blocked_contacts` | Blocage par phone_hash (user_id, phone_hash). |
| `vow.app_settings` | Paramètres app (user_id, notifications jsonb, …). |
| `vow.habits` | Habitudes (user_id, smoking, drinking, …). |
| `vow.lifestyle_preferences` | Préférences lifestyle. |
| `vow.badges` | Badges. |
| `vow.achievements` | Achievements. |
| `vow.profile_questions` | Questions de profil. |
| `vow.premium_filters` / `premium_plus_filters` | Filtres premium. |

Schéma `identity` : `identity.sessions`, `identity.refresh_tokens`, `identity.login_attempts`, `identity.idempotency_keys`.

---

## 9. API existante (référence)

**Queries GraphQL (principales)**  
`me`, `user(id)`, `profile(user_id)`, `match_(id)`, `matches_for_user(user_id, first, after)`, `message(id)`, `messages_for_match(match_id, first, after)`, `media(id)`, `media_for_user(user_id)`, `subscription(id)`, `active_subscription_for_user(user_id)`, `action(id)`, `top_picks_for_user(user_id, limit)`.

**Mutations GraphQL (principales)**  
`upsert_profile`, `send_message`, `edit_message`, `add_reaction`, `delete_message`, `add_media`, `delete_media`, `create_match`, `create_action(actor_id, target_id, action_type, origin)`, `update_my_email`, `update_my_phone_number`, `update_my_location`, `clear_my_*`, `delete_profile`, `delete_media`, `delete_match`, `delete_subscription`, `delete_action`.

**REST (principales)**  
`GET /users/{id}`, `GET /users/{id}/profile`, `GET /matches/{id}`, `GET /users/{id}/matches`, `GET /matches/{id}/messages`, `GET /users/{id}/media`, `GET /media/{id}`, `GET /subscriptions/{id}`, `GET /users/{id}/subscription`, + top_picks et autres (voir `api/src/rest.rs`).

---

## 10. Critères d’acceptation et scénarios de test

- **Discovery** : Utilisateur connecté, appel à `discoveryCandidates(limit: 20)` → liste de profils non encore likés/passés, respectant les discovery_filters, sans utilisateurs bloqués. Pagination avec `after` fonctionne.
- **Like mutuel** : User A like B, puis user B like A → un match existe pour A et B. `matches_for_user` retourne ce match pour les deux. Aucun doublon de match.
- **WebSocket** : A et B connectés en WS pour le même match ; A envoie un message (mutation ou WS) → B reçoit le message en temps réel sur la connexion WS.
- **Notifications** : Après création du match, A et B ont chacun une notification “nouveau match”. Après envoi d’un message, le destinataire a une notification “nouveau message”. Liste et mark as read fonctionnent.
- **Modération** : Modérateur liste les reports, accepte un report → le compte rapporté est sanctionné (blocage ou suspension). L’utilisateur sanctionné reçoit une erreur appropriée (Blocked / compte suspendu).
- **Paiements** : Webhook Stripe reçu (invoice.paid) → subscription créée ou mise à jour en base. Client peut appeler createCheckoutSession et être redirigé vers Stripe.

---

## 11. Risques et dépendances

- **Discovery** : dépend de `discovery_filters` et de la qualité des données (âge, localisation). Performance à surveiller (index, volume d’actions).
- **Like mutuel** : dépend de l’ordre d’appel (A like B puis B like A) ; la logique doit être dans le service après chaque create_action pour couvrir les deux ordres.
- **WebSocket** : en cas de multi-instances, prévoir Redis pub/sub (ou équivalent) pour broadcaster entre instances.
- **Notifications** : dépendance optionnelle à FCM/APNs (configuration, tokens). Le stockage et l’API in-app peuvent être livrés sans push.
- **Modération** : dépend de la définition du rôle “modérateur” (champ user ou table rôles) et de l’auth (vérification du rôle dans les resolvers).
- **Stripe** : dépendance externe (clés, webhook secret). Environnement de test Stripe recommandé.

---

## 12. Références des fichiers du projet

| Rôle | Chemin |
|------|--------|
| API entry | `vow-backend/api/src/main.rs`, `lib.rs` |
| Domain | `vow-backend/api/src/domain/*.rs` |
| Repositories | `vow-backend/api/src/repositories/*.rs` |
| Services | `vow-backend/api/src/services/*.rs` |
| GraphQL | `vow-backend/api/src/graphql/` (schema, router, queries, mutations, types, inputs, dataloaders, context) |
| REST | `vow-backend/api/src/rest.rs` |
| Auth | `vow-backend/api/src/auth.rs` |
| Erreurs | `vow-backend/api/src/error.rs` |
| State | `vow-backend/api/src/state.rs` |
| Identity | `vow-backend/services/identity/src/*.rs` |
| Migrations | `vow-backend/db/migrations/*.sql` |
| Règles projet | `vow-backend/.cursor/rules/vow-backend-project.mdc` |
| README | `vow-backend/README.md` |

---

*Document généré à partir de l’audit du backend VOW. À mettre à jour au fur et à mesure des livraisons.*
