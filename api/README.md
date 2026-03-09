# VOW GraphQL API

API backend pour VOW : le **front** parle au **back** en GraphQL, le **back** parle à **Supabase** (Postgres).

## Prérequis

- Base Postgres avec le schéma `vow` (tables définies dans `db/create-data.sql` ou via migrations).
- Pour **Supabase** : utiliser l’URL de connexion du projet (Settings → Database), avec `?sslmode=require` si nécessaire.

## Variables d’environnement

| Variable | Obligatoire | Description |
|----------|-------------|-------------|
| `DATABASE_URL` | Oui | URL Postgres (ex. Supabase). Ex. Supabase : `postgresql://postgres.[ref]:[pwd]@...pooler.supabase.com:6543/postgres?sslmode=require` |
| `CORS_ORIGINS` | Non | Origines CORS autorisées, séparées par des virgules (ex. `http://localhost:5173`). Vide = tout autoriser. |
| `HTTP_ADDR` | Non | Adresse d’écoute (défaut `0.0.0.0:3000`). |
| `JWT_JWKS_URL` | Non | URL JWKS pour valider le JWT (ex. service Identity). Si absent, aucune auth (tous les appels sont non authentifiés). |
| `JWT_ISSUER` | Non | Issuer attendu du JWT (défaut `vow-identity`). |
| `JWT_AUDIENCE` | Non | Audience attendue (défaut `vow`). |

## Démarrer l’API

```bash
cp .env.example .env
# Éditer .env : mettre DATABASE_URL (Supabase ou local) et éventuellement CORS_ORIGINS
cargo run -p api
```

- **GraphQL** : `GET` / `POST` sur `http://localhost:3000/graphql`
- **Health** : `GET http://localhost:3000/health` (vérifie la connexion DB)
- **Info** : `GET http://localhost:3000/` (nom de l’API + liens)

## Frontend ↔ Backend

1. **CORS** : configurer `CORS_ORIGINS` avec l’origine du front (ex. `http://localhost:5173` en dev).
2. **URL** : appeler `http://<host>:3000/graphql` (ou la base URL déployée).
3. **Auth** : envoyer `Authorization: Bearer <token>` si vous utilisez JWT (`JWT_JWKS_URL` configuré). La query `me` et les mutations protégées utilisent alors l’utilisateur courant.
4. **Health** : le front peut tester `GET /health` pour vérifier que le back et la DB sont OK.

## Backend ↔ Supabase

- Le back utilise **SQLx** avec l’URL fournie dans `DATABASE_URL`.
- Le schéma attendu est **`vow`** (tables `vow.users`, `vow.profiles`, etc.). Créer le schéma et les tables via les migrations ou le script `db/create-data.sql` (en l’adaptant si besoin).
- Supabase impose en général le SSL : ajouter `?sslmode=require` à l’URL de connexion.

## Exemple de requête GraphQL (front)

```graphql
query {
  __typename
  me { id email }
}

query Health {
  # ou appeler GET /health en HTTP
}
```

Mutations : voir `README_GRAPHQL.md` et les inputs dans `api/src/graphql/inputs.rs`.

---

## Tester avec Postman

### 1. Health check (sans GraphQL)

- **Méthode** : `GET`
- **URL** : `http://localhost:3000/health`
- Réponse attendue : `200` avec `{"status":"ok","database":"connected"}` si l’API et la DB sont OK.

### 2. Requêtes GraphQL

- **Méthode** : `POST`
- **URL** : `http://localhost:3000/graphql`
- **Headers** :
  - `Content-Type` : `application/json`
  - (Optionnel) `Authorization` : `Bearer <ton_jwt>` si tu utilises l’auth
- **Body** (raw, JSON) :

```json
{
  "query": "{ __typename me { id email } }"
}
```

Ou avec des variables pour une query paramétrée :

```json
{
  "query": "query GetUser($id: UUID!) { user(id: $id) { id email accountStatus } }",
  "variables": { "id": "00000000-0000-0000-0000-000000000001" }
}
```

### 3. Exemples de requêtes à coller dans Postman

**Query : type + me**
```json
{"query": "{ __typename me { id email accountStatus } }"}
```

**Query : un user par id**
```json
{"query": "query($id: UUID!) { user(id: $id) { id email } }", "variables": {"id": "<un-uuid-utilisateur>"}}
```

**Query : les matchs d’un user (paginated)**
```json
{"query": "query($userId: UUID!) { matchesForUser(userId: $userId, first: 10) { edges { node { id userOneId userTwoId } } pageInfo { hasNextPage endCursor } } }", "variables": {"userId": "<uuid>"}}
```

**Mutation : createAction (nécessite un JWT valide si auth activée)**
```json
{"query": "mutation($actorId: UUID!, $targetId: UUID!, $actionType: String!, $origin: String!) { createAction(actorId: $actorId, targetId: $targetId, actionType: $actionType, origin: $origin) { id actorId targetId actionType } }", "variables": {"actorId": "<uuid>", "targetId": "<uuid>", "actionType": "like", "origin": "swipe_deck"}}
```

Remplace `<uuid>` et `<un-uuid-utilisateur>` par de vrais UUID de ta base. Si `me` ou les mutations protégées renvoient "unauthorized", ajoute le header `Authorization: Bearer <token>`.
