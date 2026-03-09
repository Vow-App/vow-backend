# GraphQL — ce qui manque / à développer

## Déjà en place
- **Queries par id** : `user`, `profile`, `match_`, `message`, `media`, `subscription` (via DataLoaders).
- **Match** : champs `user_one` / `user_two` (résolus via UserLoader).
- **Mutations** : `upsertProfile`, `sendMessage`, `editMessage`, `addReaction`, `addMedia`, `createMatch`, `createAction`.
- **Types** : User, Profile, Match, Message, MessageReaction, Media, Action, Subscription.
- **Inputs** : ProfileInput, SendMessageInput, EditMessageInput, AddReactionInput, AddMediaInput, CreateMatchInput.

---

## À développer

### 1. Authentification JWT
- **État** : `current_user_id` est toujours `None` dans le contexte (voir `router.rs`).
- **À faire** : module `auth` (fetch JWKS, validation Bearer), extraire `Authorization` dans le handler, appeler le validateur et remplir `current_user_id`.

### 2. Query `me` — fait
- **État** : implémentée. Retourne l’utilisateur courant via `current_user_id` + UserLoader (null si non authentifié).

### 3. Queries listées avec pagination — fait
- **État** : implémenté. `graphql/connection.rs` (PageInfo, MatchEdge/Connection, MessageEdge/Connection). Queries `matchesForUser(userId, first, after)` et `messagesForMatch(matchId, first, after)`.

### 4. Queries listées simples — fait
- **État** : implémenté. `mediaForUser(userId)`, `activeSubscriptionForUser(userId)`, `action(id)`, `topPicksForUser(userId, limit)`.

### 5. Champs calculés sur les types
- **Message.reactions** — fait. Champ résolu via `get_reactions_for_message`.
- **User.profile** : profil associé (optionnel) via ProfileLoader — pas encore fait.

### 6. SupportService + TopPick — fait
- **État** : implémenté. SupportService, type TopPick (suggestedUser via UserLoader), query `topPicksForUser`.

### 7. Action en query — fait
- **État** : implémenté. `get_action` dans action_service, query `action(id): Action`.

### 8. Améliorations optionnelles
- **createAction** : accepter un input `CreateActionInput` au lieu de 4 arguments.
- **Subscriptions (realtime)** : remplacer `EmptySubscription` par des subscriptions (ex. nouveaux messages dans un match) — plus lourd (WebSocket / transport).
- **Validation des inputs** : `#[graphql(validator(...))]` sur les champs (longueurs, formats).
- **Introspection** : désactiver en production si besoin.

---

## Ordre suggéré
1. JWT + `me` (auth utilisable partout).
2. `action(id)` + `get_action` dans action_service.
3. `Message.reactions` + `get_reactions_for_message` dans message_service.
4. `mediaForUser`, `activeSubscriptionForUser`.
5. Types de connexion + `matchesForUser`, `messagesForMatch`.
6. SupportService + TopPick + `topPicksForUser`.
7. `User.profile` (optionnel).
