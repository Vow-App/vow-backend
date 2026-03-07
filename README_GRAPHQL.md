# VOW GraphQL API Documentation

## Overview

This document describes the complete GraphQL API implementation for the VOW dating platform, built on top of the existing clean architecture backend.

## Architecture

### GraphQL Layer Structure

```
src/graphql/
├── mod.rs              # Module exports
├── schema.rs            # GraphQL schema definition
├── context.rs           # GraphQL context with auth & services
├── router.rs            # Axum integration & routing
├── playground.html       # GraphQL Playground UI
├── types/               # GraphQL type definitions
│   ├── mod.rs
│   ├── common.rs       # Shared types (Pagination, ID, etc.)
│   ├── user.rs         # User types & resolvers
│   ├── profile.rs      # Profile types & resolvers
│   ├── matching.rs     # Matching types & resolvers
│   ├── messaging.rs    # Messaging types & resolvers
│   ├── interaction.rs  # Interaction types & resolvers
│   ├── media.rs        # Media types & resolvers
│   └── subscription.rs # Subscription types & resolvers
├── queries/             # Query resolvers
│   ├── mod.rs
│   ├── user.rs
│   ├── profile.rs
│   ├── matching.rs
│   ├── messaging.rs
│   ├── interaction.rs
│   ├── media.rs
│   └── subscription.rs
├── mutations/           # Mutation resolvers
│   ├── mod.rs
│   ├── user.rs
│   ├── profile.rs
│   ├── matching.rs
│   ├── messaging.rs
│   ├── interaction.rs
│   ├── media.rs
│   └── subscription.rs
├── subscriptions/       # Subscription resolvers
│   ├── mod.rs
│   ├── message.rs
│   ├── match_sub.rs
│   ├── typing.rs
│   └── notification.rs
├── resolvers/          # Complex field resolvers
│   └── mod.rs
├── dataloaders/        # N+1 query prevention
│   └── mod.rs
└── tests/              # GraphQL tests
    ├── mod.rs
    ├── integration_tests.rs
    ├── user_tests.rs
    ├── matching_tests.rs
    └── auth_tests.rs
```

## Key Features

### 🚀 Performance Optimizations

- **DataLoader Pattern**: Prevents N+1 queries with batch loading
- **Connection-based Pagination**: Efficient cursor-based pagination
- **Query Complexity Limits**: Prevents abusive queries
- **Query Depth Limits**: Prevents deeply nested queries
- **Async Resolvers**: Non-blocking database operations

### 🔐 Authentication & Security

- **JWT Integration**: Automatic token extraction and validation
- **Context-based Auth**: User context injected into all resolvers
- **Type Safety**: Compile-time checked GraphQL schema
- **Input Validation**: Comprehensive request validation

### 📡 Real-time Features

- **WebSocket Support**: Real-time subscriptions
- **Message Events**: Live messaging updates
- **Match Notifications**: Instant match notifications
- **Typing Indicators**: Real-time typing status

### 🛠️ Developer Experience

- **GraphQL Playground**: Interactive query explorer
- **Schema Introspection**: Auto-generated documentation
- **Type Safety**: Full TypeScript compatibility
- **Error Handling**: Structured error responses

## API Endpoints

### Core Endpoints

- `POST /graphql` - GraphQL queries & mutations
- `GET /graphql` - GraphQL Playground
- `WS /graphql/ws` - WebSocket subscriptions
- `GET /graphql/schema` - SDL schema download
- `GET /graphql/health` - Health check

## GraphQL Schema

### Root Types

```graphql
type Query {
    # User queries
    me: User
    user(id: ID!): User
    nearbyUsers(input: NearbyUsersInput!): NearbyUsersResponse
    
    # Matching queries
    matches(input: GetMatchesInput!): MatchesResponse
    discovery(input: DiscoveryInput!): DiscoveryResponse
    topPicks(input: GetTopPicksInput!): DiscoveryResponse
    matchStatistics: MatchStatsResponse
    mutualLikes: [User!]!
    
    # Messaging queries
    messages(matchId: ID!, input: GetMessagesInput!): MessageConnection
    conversations: ConversationConnection
    
    # Profile queries
    profile(userId: ID!): Profile
    searchProfiles(input: SearchInput!): ProfileConnection
    
    # Media queries
    media(userId: ID!): MediaConnection
    
    # Subscription queries
    mySubscription: Subscription
    subscriptionHistory: SubscriptionConnection
}

type Mutation {
    # User mutations
    signup(input: SignupInput!): AuthResponse!
    login(input: LoginInput!): AuthResponse!
    updateUser(input: UpdateUserInput!): User
    changePassword(input: ChangePasswordInput!): MutationResponse!
    resetPassword(input: ResetPasswordInput!): MutationResponse!
    blockContact(input: BlockContactInput!): MutationResponse!
    updateLocation(input: UpdateLocationInput!): MutationResponse!
    deleteAccount: MutationResponse!
    
    # Matching mutations
    swipe(input: SwipeInput!): MatchResponse!
    superLike(input: SuperLikeInput!): MatchResponse!
    unmatch(matchId: ID!): MutationResponse!
    refreshTopPicks: MutationResponse!
    boostProfile: MutationResponse!
    revertAction(input: RevertActionInput!): MutationResponse!
    
    # Messaging mutations
    sendMessage(input: SendMessageInput!): Message!
    editMessage(messageId: ID!, input: EditMessageInput!): Message!
    markMessageRead(messageId: ID!): MutationResponse!
    reactToMessage(messageId: ID!, input: ReactToMessageInput!): MessageReaction!
    deleteMessage(messageId: ID!): MutationResponse!
    
    # Profile mutations
    createProfile(input: CreateProfileInput!): Profile!
    updateProfile(input: UpdateProfileInput!): Profile!
    updateHabits(input: UpdateHabitsInput!): Profile!
    updateLifestyle(input: UpdateLifestyleInput!): Profile!
    updateSettings(input: UpdateSettingsInput!): Profile!
    updateDiscoveryFilters(input: UpdateDiscoveryFiltersInput!): Profile!
    updatePremiumFilters(input: UpdatePremiumFiltersInput!): Profile!
    
    # Media mutations
    uploadMedia(input: UploadMediaInput!): Media!
    updateMedia(mediaId: ID!, input: UpdateMediaInput!): Media!
    deleteMedia(mediaId: ID!): MutationResponse!
    reorderMedia(input: ReorderMediaInput!): MutationResponse!
    
    # Subscription mutations
    createSubscription(input: CreateSubscriptionInput!): Subscription!
    updateSubscription(input: UpdateSubscriptionInput!): Subscription!
    cancelSubscription: MutationResponse!
    resumeSubscription: Subscription!
}

type Subscription {
    messageReceived(matchId: ID!): MessageReceivedPayload!
    messageRead(matchId: ID!): MessageReadPayload!
    messageEdited(matchId: ID!): MessageEditedPayload!
    matchCreated: MatchCreatedPayload!
    typingIndicator(matchId: ID!): TypingPayload!
    notificationReceived: NotificationPayload!
}
```

### Common Types

```graphql
# Pagination
type Connection<T> {
    edges: [Edge<T!]!
    pageInfo: PageInfo!
}

type Edge<T> {
    node: T!
    cursor: String!
}

type PageInfo {
    hasNextPage: Boolean!
    hasPreviousPage: Boolean!
    startCursor: String
    endCursor: String
}

# ID Type
scalar GraphQLID

# Upload Type
scalar FileUpload

# Response Types
type MutationResponse<T> {
    success: Boolean!
    data: T
    errors: [FieldError!]
}

type QueryResponse<T> {
    data: T
    errors: [FieldError!]
}

type FieldError {
    field: String!
    message: String!
}
```

## Usage Examples

### Authentication

```graphql
mutation Signup {
  signup(input: {
    email: "user@example.com"
    password: "securePassword123"
    fullName: "John Doe"
    birthDate: "1990-01-01"
    gender: MALE
    bio: "Software developer who loves hiking"
  }) {
    success
    data {
      accessToken
      refreshToken
      user {
        id
        email
        isVerified
      }
    }
  }
}
```

### Matching

```graphql
query GetMatches {
  matches(input: { first: 20 }) {
    edges {
      node {
        id
        matchScore
        createdAt
        userOne {
          id
          fullName
          bio
        }
        userTwo {
          id
          fullName
          bio
        }
      }
      cursor
    }
    pageInfo {
      hasNextPage
      endCursor
    }
  }
}
```

### Real-time Messaging

```graphql
subscription MessageReceived($matchId: ID!) {
  messageReceived(matchId: $matchId) {
    message {
      id
      body
      contentType
      sender {
        id
        fullName
      }
      sentAt
    }
    matchId
    senderId
  }
}
```

### Discovery with Filters

```graphql
query Discovery {
  discovery(input: {
    first: 20
    maxDistance: 50
    minAge: 18
    maxAge: 30
  }) {
    edges {
      node {
        id
        fullName
        bio
        birthDate
        gender
        city
        country
        height
        interests
      }
      cursor
    }
    pageInfo {
      hasNextPage
      endCursor
    }
  }
}
```

## Performance Features

### DataLoader Implementation

```rust
// Automatic batching of user queries
let users = user_loader.load_many(user_ids).await?;
```

### Cursor-based Pagination

```graphql
query GetMessages($cursor: String) {
  messages(matchId: "123", input: {
    first: 50
    after: $cursor
  }) {
    edges {
      node { id body }
      cursor
    }
    pageInfo {
      hasNextPage
      endCursor
    }
  }
}
```

### Query Complexity Limits

- **Default Limit**: 1000 complexity points
- **Depth Limit**: 10 levels deep
- **Automatic Batching**: DataLoader prevents N+1 queries

## Testing

### Running Tests

```bash
cargo test --package common --lib graphql::tests
```

### Test Coverage

- ✅ Query validation
- ✅ Mutation execution
- ✅ Subscription handling
- ✅ Error scenarios
- ✅ Authentication flow
- ✅ Pagination logic
- ✅ DataLoader batching

## Integration with Existing Architecture

### Service Layer Integration

The GraphQL layer **reuses existing services**:

- `UserService` → UserQuery/UserMutation
- `MatchingService` → MatchingQuery/MatchingMutation
- `MessagingService` → MessagingQuery/MessagingMutation
- `ProfileService` → ProfileQuery/ProfileMutation
- `MediaService` → MediaQuery/MediaMutation

### Repository Layer Preservation

All **existing repositories** remain unchanged:
- SQLx queries preserved
- Connection pooling maintained
- Transaction handling intact
- Database schema unchanged

### Authentication Integration

JWT authentication works seamlessly:
- Token extraction from headers
- User context injection
- Service layer authorization
- Error handling propagation

## Deployment

### Environment Variables

```bash
DATABASE_URL=postgresql://user:pass@localhost/vow
JWT_SECRET=your-super-secret-key
JWT_REFRESH_SECRET=your-refresh-secret
REDIS_URL=redis://localhost:6379
```

### Docker Integration

```dockerfile
FROM rust:1.75 as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates
COPY --from=builder /app/target/release/vow-api /usr/local/bin/
EXPOSE 8080
CMD ["vow-api"]
```

## Migration from REST

### Parallel Support

Both REST and GraphQL APIs can run simultaneously:
- REST: `/api/v1/*` endpoints
- GraphQL: `/graphql` endpoint
- Shared services and repositories
- Independent authentication middleware

### Gradual Migration

1. **Phase 1**: Deploy GraphQL alongside REST
2. **Phase 2**: Migrate client queries to GraphQL
3. **Phase 3**: Deprecate REST endpoints
4. **Phase 4**: Remove REST layer

This GraphQL implementation provides a modern, efficient, and type-safe API while preserving all existing business logic and database operations.
