# VOW GraphQL API

GraphQL layer for VOW, aligned to `db/create-data.sql` (schema `vow`). Implemented with **async-graphql** and **Axum**.

## Endpoints

- **GET /graphql** — Redirige vers [Apollo Studio Sandbox](https://studio.apollographql.com/sandbox/explorer) avec l’endpoint local pré-rempli. POST vos requêtes sur `/graphql`.
- **POST /graphql** — GraphQL queries and mutations

## Schema and mapping

- **Mapping doc:** [db/graphql-mapping.md](db/graphql-mapping.md) — tables, columns, enums, FKs, indexes.
- **Validation:** [db/validate-report.md](db/validate-report.md) — DDL notes and alignment.

## Example queries

```graphql
query GetUser($id: UUID!) {
  user(id: $id) {
    id
    email
    phoneNumber
    isVerified
    accountStatus
    location
    createdAt
  }
}

query GetProfile($userId: UUID!) {
  profile(userId: $userId) {
    userId
    fullName
    bio
    birthDate
    gender
    city
    country
  }
}

query MatchesForUser($userId: UUID!, $first: Int, $after: String) {
  matchesForUser(userId: $userId, first: $first, after: $after) {
    edges {
      cursor
      node {
        id
        userOneId
        userTwoId
        matchScore
        isDeleted
        createdAt
      }
    }
    pageInfo {
      hasNextPage
      endCursor
    }
  }
}
```

## Example mutations (CRUD)

### User / Profile

```graphql
mutation UpdateMyEmail($email: String!) {
  updateMyEmail(newEmail: $email) {
    id
    email
    accountStatus
  }
}

mutation ClearMyLocation {
  clearMyLocation {
    id
    location
  }
}

mutation UpsertProfile($profile: ProfileInput!) {
  upsertProfile(profile: $profile) {
    userId
    fullName
    bio
  }
}

mutation DeleteProfile {
  deleteProfile {
    userId
    fullName
  }
}
```

### Matches / Messages / Media / Subscriptions / Actions

```graphql
mutation CreateMatch($input: CreateMatchInput!) {
  createMatch(input: $input) {
    id
    userOneId
    userTwoId
    matchScore
  }
}

mutation DeleteMatch($id: UUID!) {
  deleteMatch(matchId: $id) {
    id
    isDeleted
  }
}

mutation SendMessage($input: SendMessageInput!) {
  sendMessage(input: $input) {
    id
    matchId
    senderId
    body
    sentAt
  }
}

mutation AddMedia($input: AddMediaInput!) {
  addMedia(input: $input) {
    id
    userId
    url
    type
  }
}

mutation DeleteMedia($id: UUID!) {
  deleteMedia(mediaId: $id) {
    id
    userId
  }
}

mutation DeleteSubscription($id: UUID!) {
  deleteSubscription(id: $id) {
    id
    userId
    status
  }
}

mutation CreateAction($actorId: UUID!, $targetId: UUID!, $actionType: String!, $origin: String!) {
  createAction(
    actorId: $actorId
    targetId: $targetId
    actionType: $actionType
    origin: $origin
  ) {
    id
    actorId
    targetId
    actionType
    origin
    createdAt
  }
}

mutation DeleteAction($id: UUID!) {
  deleteAction(id: $id) {
    id
    actorId
    targetId
  }
}
```

Variables (e.g. pour `CreateAction`) :

- `actionType` : `like`, `pass`, `super_like`, `super_message`, `revert`, `delete`, `report`, `block`
- `origin` : `swipe_deck`, `explore`, `top_picks`

## Pagination

Cursor-based pagination is supported in services (e.g. `get_matches_for_user`, `get_messages_for_match`) with `limit` and `cursor`. Expose them via GraphQL connections (e.g. `async_graphql::connection::Connection`) in query fields as needed.

## Security

- **Authentication:** GraphQL context includes `current_user_id: Option<Uuid>`. Validate JWT (e.g. via Identity service JWKS) and set it; mutations that require auth should return an error when `current_user_id` is `None` or does not match the actor.
- **Authorization:** Resolvers call service methods only; enforce “current user can only act as themselves” and “blocked users” in services.
- Do not use Supabase client-side keys; server uses service_role DB connection only.

## Running locally

1. Set `DATABASE_URL` in `.env` (e.g. Supabase connection string). No Postgres container in this repo.
2. Start infra: `docker-compose up -d redis` (optional: minio, prometheus, grafana).
3. Apply schema: `make migrate` or run migrations so schema `vow` exists.
4. Run API:
   ```bash
   cargo run -p api
   ```
4. Open http://localhost:3000/graphql and POST queries to http://localhost:3000/graphql.

## Tests

- Unit: `cargo test -p api`
- Workspace: `cargo test --workspace`
- Integration/E2E: use `scripts/e2e_graphql.sh` with docker-compose (see below).

## Limits

- Depth limit: 10
- Complexity limit: 2000

Configured in `api/src/graphql/schema.rs`.
