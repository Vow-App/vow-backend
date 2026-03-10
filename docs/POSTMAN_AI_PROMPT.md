# Prompt pour l’IA Postman — configuration du projet VOW Backend

Copie tout le bloc ci‑dessous et colle‑le dans l’assistant IA de Postman (le projet Postman est déjà connecté au dépôt GitHub vow-backend).

---

## Début du prompt à copier

Configure Postman pour le projet **VOW Backend** (API GraphQL Rust/Axum, dépôt GitHub déjà connecté).

### 1. Environnement

Crée un environnement **VOW Local** avec au minimum :

- **api_url** : `http://localhost:3000` (API tourne sur le port 3000)
- **identity_url** : `http://localhost:8080` (service Identity pour Signup/Login/Logout)
- **auth_token** : (vide par défaut ; à remplir avec l’`access_token` renvoyé par Identity Login)
- **user_id** : un UUID utilisateur réel (ex. depuis `vow.users`)
- **match_id** : un UUID de match réel
- **media_id** : un UUID de média réel

### 2. Collection « VOW GraphQL API »

Crée une collection **VOW GraphQL API** qui utilise l’environnement et :

- **Auth de la collection** : Type **Bearer Token**, valeur `{{auth_token}}` (optionnel ; pour les requêtes qui nécessitent un JWT).

#### Requêtes HTTP (non GraphQL)

1. **API Info**  
   - Méthode : **GET**  
   - URL : `{{base_url}}/`  
   - Description : Infos de l’API (nom, lien GraphQL, health).

2. **Health Check**  
   - Méthode : **GET**  
   - URL : `{{base_url}}/health`  
   - Description : Vérifie que l’API et la base de données répondent. Réponse attendue : `200` avec `{"status":"ok","database":"connected"}`.

#### Requêtes GraphQL (POST /graphql)

Pour toutes les requêtes ci‑dessous :

- Méthode : **POST**
- URL : `{{base_url}}/graphql`
- Headers :  
  - `Content-Type` : `application/json`
- Body : **raw**, **JSON**

Crée les requêtes suivantes dans la collection :

1. **GraphQL – Introspection**  
   - Body :
   ```json
   {
     "query": "{ __typename }"
   }
   ```

2. **GraphQL – Me**  
   - Body :
   ```json
   {
     "query": "{ me { id email accountStatus } }"
   }
   ```
   - (Renvoie l’utilisateur courant si un JWT valide est envoyé.)

3. **GraphQL – User by ID**  
   - Body avec variables :
   ```json
   {
     "query": "query GetUser($id: UUID!) { user(id: $id) { id email accountStatus createdAt } }",
     "variables": { "id": "00000000-0000-0000-0000-000000000001" }
   }
   ```
   - Remplacer l’UUID dans `variables` par un vrai ID utilisateur de la base.

4. **GraphQL – Profile by user ID**  
   - Body :
   ```json
   {
     "query": "query GetProfile($userId: UUID!) { profile(userId: $userId) { userId fullName bio birthDate gender city country } }",
     "variables": { "userId": "00000000-0000-0000-0000-000000000001" }
   }
   ```

5. **GraphQL – Matches for user (paginated)**  
   - Body :
   ```json
   {
     "query": "query MatchesForUser($userId: UUID!, $first: Int, $after: String) { matchesForUser(userId: $userId, first: $first, after: $after) { edges { node { id userOneId userTwoId matchScore createdAt } cursor } pageInfo { hasNextPage endCursor } } }",
     "variables": { "userId": "00000000-0000-0000-0000-000000000001", "first": 10, "after": null }
   }
   ```

6. **GraphQL – Messages for match (paginated)**  
   - Body :
   ```json
   {
     "query": "query MessagesForMatch($matchId: UUID!, $first: Int) { messagesForMatch(matchId: $matchId, first: $first) { edges { node { id body senderId sentAt } cursor } pageInfo { hasNextPage endCursor } } }",
     "variables": { "matchId": "00000000-0000-0000-0000-000000000001", "first": 20 }
   }
   ```

7. **GraphQL – Mutation createAction**  
   - Body :
   ```json
   {
     "query": "mutation CreateAction($actorId: UUID!, $targetId: UUID!, $actionType: String!, $origin: String!) { createAction(actorId: $actorId, targetId: $targetId, actionType: $actionType, origin: $origin) { id actorId targetId actionType origin createdAt } }",
     "variables": {
       "actorId": "00000000-0000-0000-0000-000000000001",
       "targetId": "00000000-0000-0000-0000-000000000002",
       "actionType": "like",
       "origin": "swipe_deck"
     }
   }
   ```
   - `actionType` : `like`, `pass`, `super_like`, `super_message`, `revert`, `delete`, `report`, `block`  
   - `origin` : `swipe_deck`, `explore`, `top_picks`  
   - Si l’auth JWT est activée, l’`actorId` doit être l’utilisateur du token et le header `Authorization: Bearer {{auth_token}}` doit être envoyé (via l’auth de la collection ou du dossier).

8. **GraphQL – Media for user**  
   - Body :
   ```json
   {
     "query": "query MediaForUser($userId: UUID!) { mediaForUser(userId: $userId) { id url type blurRate position } }",
     "variables": { "userId": "00000000-0000-0000-0000-000000000001" }
   }
   ```

- 9. **GraphQL – Top picks for user**  
   - Body :
   ```json
   {
     "query": "query TopPicks($userId: UUID!, $limit: Int) { topPicksForUser(userId: $userId, limit: $limit) { suggestedUserId suggestedUser { id email } } }",
     "variables": { "userId": "00000000-0000-0000-0000-000000000001", "limit": 10 }
   }
   ```

En plus de ces exemples, la collection doit couvrir les mutations CRUD suivantes (toutes via `POST {{api_url}}/graphql`) :

- **Profil** : `upsertProfile(profile: ProfileInput!)`, `deleteProfile()`.
- **Utilisateur** : `updateMyEmail`, `updateMyPhoneNumber`, `updateMyLocation`, `clearMyEmail`, `clearMyPhoneNumber`, `clearMyLocation`.
- **Messages** : `sendMessage`, `editMessage`, `addReaction`, `deleteMessage`.
- **Media** : `addMedia`, `deleteMedia`, `mediaForUser`, `media`.
- **Matches** : `createMatch`, `matchesForUser`, `match`, `deleteMatch` (soft delete).
- **Subscriptions** : `subscription`, `activeSubscriptionForUser`, `deleteSubscription`.
- **Actions** : `createAction`, `action`, `deleteAction`.

### 3. Résumé

- **Environnement** : `api_url`, `auth_token`, `user_id`, `match_id`, `media_id` (placeholders à adapter).
- **Collection VOW GraphQL API** :  
  - Auth Bearer sur la collection (`{{auth_token}}`).  
  - Requêtes GET `/` et `/health`.  
  - Requêtes POST `/graphql` avec body JSON (query + variables) pour toutes les queries/mutations CRUD listées ci‑dessus.
- Toujours remplacer les UUID d’exemple dans les `variables` par des IDs réels de la base VOW (schéma `vow` dans Postgres/Supabase).

Une fois la collection et l’environnement créés, sélectionne l’environnement **VOW Local**, lance l’API avec `cargo run -p api` dans le repo, puis envoie **Health Check** pour vérifier que tout fonctionne.

---

## Fin du prompt à copier
