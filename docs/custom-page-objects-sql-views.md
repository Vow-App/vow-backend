# Objets GraphQL par page (pagination unifiee type DiscoveryPagination)

Ce document definit une version GraphQL unifiee pour le front:

- Toutes les listes paginees utilisent strictement: `items`, `hasNextPage`, `endCursor`.
- Chaque page expose un set de champs "max affichage" (cartes, detail, metadata UI).
- Les exemples sont alignes avec les types existants dans `api/src/graphql/types/`.
- Les enumerations du domaine (statut compte, genre, actions, medias, abonnement,
etc.) sont documentees en **enums GraphQL** (section 1); les ecarts avec l’API
actuelle (encore `String` sur certains inputs) sont indiques pres des mutations.

## 1) Contrat de pagination unique

Inspiration directe de `DiscoveryPagination`.

```graphql
type Pagination {
  hasNextPage: Boolean!
  endCursor: String!
}
```

```graphql
type DiscoveryPagination {
  items: [DiscoveryCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}
```

### Convention proposee pour toutes les pages liste

```graphql
type MatchPagination {
  items: [MatchCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}

type MessagePagination {
  items: [MessageCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}
```

> Convention voulue: plus d'objet `edges` dans les contrats front documentes.

### Enums et types partages (contrat cible)

Valeurs en **snake_case** alignees sur Postgres / `api/src/domain/enums.rs`.
`AccountStatus` cote API actuelle: enum GraphQL (`api/src/graphql/types/user.rs`).
Les autres champs restent en `String` quand ce sont de vraies chaines libres (email,
bio, WKT / serialisation pour `location`, JSON pour `metadata` / `interests`, etc.).

```graphql
enum AccountStatus {
  activated
  banned
  deleted
}

enum Gender {
  male
  female
  non_binary
  other
}

enum EducationLevel {
  high_school
  bachelor
  master
  phd
}

enum ContentType {
  text
  gif
  audio
}

enum MediaType {
  picture
  video
  gif
  audio
}

enum ActionType {
  like
  pass
  super_like
  super_message
  revert
  delete
  report
  block
}

enum ActionOrigin {
  swipe_deck
  explore
  top_picks
}

enum SubscriptionTier {
  plus
  gold
  platinum
}

enum SubscriptionStatus {
  activated
  expired
  past_due
}

enum BillingCycle {
  weekly
  monthly
  semiannually
  annually
}

type User {
  id: UUID!
  email: String
  phoneNumber: String
  isVerified: Boolean!
  accountStatus: AccountStatus!
  location: String
  isDeleted: Boolean!
  createdAt: DateTime!
  updatedAt: DateTime!
}

type Profile {
  userId: UUID!
  fullName: String!
  birthDate: Date!
  bio: String
  gender: Gender!
  city: String
  country: String
  pronoun: [String!]
  height: Int
  funFact: String
  jobTitle: String
  company: String
  school: String
  educationLevel: EducationLevel
  spokenLanguages: [String!]
  interests: String
}

type Media {
  id: UUID!
  userId: UUID!
  url: String!
  type: MediaType!
  isValidated: Boolean!
  blurRate: Float!
  position: Int!
  createdAt: DateTime!
  updatedAt: DateTime
}

type ActiveSubscription {
  id: UUID!
  userId: UUID!
  tier: SubscriptionTier!
  status: SubscriptionStatus!
  billingCycle: BillingCycle!
  expiresAt: DateTime!
  createdAt: DateTime!
}

type Subscription {
  id: UUID!
  userId: UUID!
  tier: SubscriptionTier!
  status: SubscriptionStatus!
  billingCycle: BillingCycle!
  expiresAt: DateTime!
  createdAt: DateTime!
}

type LastMessage {
  id: UUID!
  senderId: UUID!
  body: String
  contentType: ContentType
  sentAt: DateTime
}

type MessageReaction {
  messageId: UUID!
  userId: UUID!
  emoji: String!
  createdAt: DateTime!
}

type UserForMessage {
  id: UUID!
  isVerified: Boolean!
  accountStatus: AccountStatus!
  location: String
  isDeleted: Boolean!
  fullName: String!
}

type Action {
  id: UUID!
  actorId: UUID!
  targetId: UUID!
  actionType: ActionType!
  origin: ActionOrigin!
  metadata: String
  createdAt: DateTime
}
```

---

## 2) Swipe / Discovery (version enrichie max affichage)

### Schema cible (carte composee)

```graphql
type DiscoveryCard {
  user: User!
  profile: Profile!
  medias: [Media!]!
  activeSubscription: ActiveSubscription
  isTopPick: Boolean!
}

type DiscoveryPagination {
  items: [DiscoveryCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}

extend type Query {
  getDiscoveryPagination(limit: Int, after: String): DiscoveryPagination!
}
```

### Query (max affichage — cible une fois la carte implementee)

```graphql
query GetDiscoveryPagination($limit: Int, $after: String) {
  getDiscoveryPagination(limit: $limit, after: $after) {
    items {
      user {
        id
        email
        phoneNumber
        isVerified
        accountStatus
        location
        isDeleted
        createdAt
        updatedAt
      }
      profile {
        userId
        fullName
        birthDate
        bio
        gender
        city
        country
        pronoun
        height
        funFact
        jobTitle
        company
        school
        educationLevel
        spokenLanguages
        interests
      }
      medias {
        id
        userId
        url
        type
        isValidated
        blurRate
        position
        createdAt
        updatedAt
      }
      activeSubscription {
        id
        userId
        tier
        status
        billingCycle
        expiresAt
        createdAt
      }
      isTopPick
    }
    hasNextPage
    endCursor
  }
}
```

---

## 3) Liste des matchs (pagination)

### Schema cible (carte composee)

```graphql
type MatchCard {
  id: UUID!
  matchScore: Float!
  isDeleted: Boolean!
  createdAt: DateTime!
  updatedAt: DateTime
  userOne: User
  userTwo: User
  lastMessage: LastMessage
}

type MatchPagination {
  items: [MatchCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}

extend type Query {
  getMatchPagination(userId: UUID!, limit: Int, after: String): MatchPagination!
}
```

### Query (max affichage — cible une fois la carte implementee)

```graphql
query GetMatchPagination($userId: UUID!, $limit: Int, $after: String) {
  getMatchPagination(userId: $userId, limit: $limit, after: $after) {
    items {
      id
      matchScore
      isDeleted
      createdAt
      updatedAt
      userOne {
        id
        email
        phoneNumber
        isVerified
        accountStatus
        location
        isDeleted
        createdAt
        updatedAt
      }
      userTwo {
        id
        email
        phoneNumber
        isVerified
        accountStatus
        location
        isDeleted
        createdAt
        updatedAt
      }
      lastMessage {
        id
        senderId
        body
        contentType
        sentAt
      }
    }
    hasNextPage
    endCursor
  }
}
```

---

## 4) Conversation (pagination)

### Schema cible (carte composee)

```graphql
type MatchForMessage {
  id: UUID!
  matchScore: Float!
  isDeleted: Boolean!
  createdAt: DateTime!
  updatedAt: DateTime!
  userForMessage: UserForMessage!
}

type MessageCard {
  id: UUID!
  matchId: UUID!
  senderId: UUID!
  parentMessageId: UUID
  metadata: String
  contentType: ContentType
  body: String
  isEdited: Boolean!
  editHistory: String
  sentAt: DateTime
  deliveredAt: DateTime
  readAt: DateTime
  editedAt: DateTime
  reactions: [MessageReaction!]!
  match: MatchForMessage!
}

type MessagePagination {
  items: [MessageCard!]!
  hasNextPage: Boolean!
  endCursor: String!
}

extend type Query {
  getMessagePagination(matchId: UUID!, limit: Int, after: String): MessagePagination!
}
```

### Query (max affichage — cible une fois la carte implementee)

```graphql
query GetMessagePagination($matchId: UUID!, $limit: Int, $after: String) {
  getMessagePagination(matchId: $matchId, limit: $limit, after: $after) {
    items {
      id
      senderId
      parentMessageId
      contentType
      body
      metadata
      isEdited
      editHistory
      sentAt
      deliveredAt
      readAt
      editedAt
      reactions {
        messageId
        userId
        emoji
        createdAt
      }
      match {
        id
        matchScore
        isDeleted
        createdAt
        updatedAt
        userForMessage {
          id
          isVerified
          accountStatus
          location
          isDeleted
          fullName
        }
      }
    }
    hasNextPage
    endCursor
  }
}
```

> userForMessage : correspond à la personne avec qui l'utilisateur connecté à match, inutile de fournir les données de l'utilisateur local

---

## 5) Page profil (tout affichable)

### Schema cible (objet compose)

```graphql
type ProfileCard {
  user: User!
  profile: Profile!
  medias: [Media!]!
  activeSubscription: ActiveSubscription
}

extend type Query {
  getProfile(userId: UUID!): ProfileCard
}
```

### Query composee (max affichage)

```graphql
query GetProfile($userId: UUID!) {
  getProfile(userId: $userId) {
    user {
      id
      email
      phoneNumber
      isVerified
      accountStatus
      location
      isDeleted
      createdAt
      updatedAt
    }
    profile {
      userId
      fullName
      birthDate
      bio
      gender
      city
      country
      pronoun
      height
      funFact
      jobTitle
      company
      school
      educationLevel
      spokenLanguages
      interests
    }
    medias {
      id
      userId
      url
      type
      isValidated
      blurRate
      position
      createdAt
      updatedAt
    }
    activeSubscription {
      id
      userId
      tier
      status
      billingCycle
      expiresAt
      createdAt
    }
  }
}
```

---

## 6) Page top picks

### Schema cible (objet compose)

```graphql
type TopPickCard {
  user: User!
  profile: Profile!
  medias: [Media!]!
  activeSubscription: ActiveSubscription
}

extend type Query {
  getTopPicks(userId: UUID!): [TopPickCard]!
}
```

### Query composee (max affichage)

```graphql
query GetTopPicks($userId: UUID!) {
  getTopPicks(userId: $userId) {
    user {
      id
      email
      phoneNumber
      isVerified
      accountStatus
      location
      createdAt
      updatedAt
    }
    profile {
      fullName
      birthDate
      bio
      gender
      city
      country
      pronoun
      height
      funFact
      jobTitle
      company
      school
      educationLevel
      spokenLanguages
      interests
    }
    medias {
      id
      url
      type
      isValidated
      blurRate
      position
      createdAt
      updatedAt
    }
    activeSubscription {
      id
      tier
      status
      billingCycle
      expiresAt
      createdAt
    }
  }
}
```

> Actuellement TopPickCard et ProfileCard sont les types, mais on les garde distinct car TopPickCard sera amené à évolué

---

## 7) Quota

### Schema cible (objet compose)

```graphql
type DiscoveryQuotas {
  likesUsedToday: Int!
  likesLimit: Int!
}

type TopPicksQuotas {
  likesUsedToday: Int!
  likesLimit: Int!
}

type Quotas {
  discoveryQuotas: DiscoveryQuotas!
  topPicksQuotas: TopPicksQuotas!
}

extend type Query {
  getQuotas(userId: UUID!): Quotas!
}
```

## Query quota

```graphql
query GetQuotas($userId: UUID!) {
  getQuotas(userId: $userId) {
    discoveryQuotas {
      likesUsedToday
      likesLimit
    }
    topPicksQuotas {
      likesUsedToday
      likesLimit
    }
  }
}
```

---

## 8) Mutations (toutes celles exposees par l'API)

Source de verite: `api/src/graphql/mutations/mod.rs` (noms camelCase:
`sendMessage`, `updateProfile`, `createAction`, ...).

Les **fragments** reprennent les memes champs que les queries des sections 2 a 7
(`MatchCard`, `MessageCard`, `ProfileCard`, etc.). Tant que le retour d’une
mutation reste un type « plat » (`Message`, `Match`, `Profile`, ...), n’utiliser
que le fragment compatible (ex. `MessageFragment` sur `Message`). Le fragment
`MessageCardFragment` sert de contrat commun avec `getMessagePagination` (section 4)
des que le retour expose le type `MessageCard` (ou des resolvers equivalents sur
`Message`).

### 8.1 Fragment — `MatchCard` (aligne section 3, `getMatchPagination`)

```graphql
fragment MatchCardFragment on MatchCard {
  id
  matchScore
  isDeleted
  createdAt
  updatedAt
  userOne {
    id
    email
    phoneNumber
    isVerified
    accountStatus
    location
    isDeleted
    createdAt
    updatedAt
  }
  userTwo {
    id
    email
    phoneNumber
    isVerified
    accountStatus
    location
    isDeleted
    createdAt
    updatedAt
  }
  lastMessage {
    id
    senderId
    body
    contentType
    sentAt
  }
}
```

### 8.2 Fragment — `Message` actuel (sans `match` imbrique)

```graphql
fragment MessageFragment on Message {
  id
  matchId
  senderId
  parentMessageId
  contentType
  body
  metadata
  isEdited
  editHistory
  sentAt
  deliveredAt
  readAt
  editedAt
  reactions {
    messageId
    userId
    emoji
    createdAt
  }
}
```

### 8.3 Fragment — `MessageCard` (aligne section 4, `getMessagePagination`)

```graphql
fragment MessageCardFragment on MessageCard {
  id
  matchId
  senderId
  parentMessageId
  contentType
  body
  metadata
  isEdited
  editHistory
  sentAt
  deliveredAt
  readAt
  editedAt
  reactions {
    messageId
    userId
    emoji
    createdAt
  }
  match {
    id
    matchScore
    isDeleted
    createdAt
    updatedAt
    userForMessage {
      id
      isVerified
      accountStatus
      location
      isDeleted
      fullName
    }
  }
}
```

### 8.4 Fragment — `ProfileCard` (aligne section 5, `getProfile`)

```graphql
fragment ProfileCardFragment on ProfileCard {
  user {
    id
    email
    phoneNumber
    isVerified
    accountStatus
    location
    isDeleted
    createdAt
    updatedAt
  }
  profile {
    userId
    fullName
    birthDate
    bio
    gender
    city
    country
    pronoun
    height
    funFact
    jobTitle
    company
    school
    educationLevel
    spokenLanguages
    interests
  }
  medias {
    id
    userId
    url
    type
    isValidated
    blurRate
    position
    createdAt
    updatedAt
  }
  activeSubscription {
    id
    userId
    tier
    status
    billingCycle
    expiresAt
    createdAt
  }
}
```

### 8.5 Discovery / swipe — actions

Types cible: `ActionType`, `ActionOrigin` (section 1). L’API actuelle accepte encore  
des `String` pour `actionType` / `origin`; apres migration schema, utiliser les  
enums ci-dessous.

```graphql
mutation CreateAction(
  $actorId: UUID!
  $targetId: UUID!
  $actionType: ActionType!
  $origin: ActionOrigin!
) {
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
    metadata
    createdAt
  }
}
```

```graphql
mutation DeleteAction($id: UUID!) {
  deleteAction(id: $id) {
    id
    actorId
    targetId
    actionType
    origin
    metadata
    createdAt
  }
}
```

### 8.6 Liste des matchs — creer / supprimer un match

Meme selection que `getMatchPagination` (section 3). Si `lastMessage` n’est pas
encore expose sur le type `Match`, retirer ce sous-champ du fragment
`MatchCardFragment` pour ces mutations.

```graphql
mutation CreateMatch($input: CreateMatchInput!) {
  createMatch(input: $input) {
    ...MatchCardFragment
  }
}
```

```graphql
mutation DeleteMatch($matchId: UUID!) {
  deleteMatch(matchId: $matchId) {
    ...MatchCardFragment
  }
}
```

### 8.7 Conversation — envoyer, editer, supprimer, reaction

`SendMessageInput.contentType` cible: enum `ContentType` (section 1); l’API actuelle
utilise encore `String` (`text`, `gif`, `audio`).

Retour actuel: type `Message` → utiliser `MessageFragment`. Si le retour devient
`MessageCard`, remplacer par `...MessageCardFragment` (meme forme que section 4).

```graphql
input SendMessageInput {
  matchId: UUID!
  senderId: UUID!
  parentMessageId: UUID
  contentType: ContentType!
  body: String!
}

input EditMessageInput {
  id: UUID!
  body: String!
}

input ReactionInput {
  id: UUID!
  emoji: String!
}
```

```graphql
mutation SendMessage($input: SendMessageInput!) {
  sendMessage(input: $input) {
    ...MessageFragment
  }
}
```

```graphql
mutation EditMessage($input: EditMessageInput!) {
  editMessage(input: $input) {
    ...MessageFragment
  }
}
```

```graphql
mutation AddReaction($input: ReactionInput!) {
  addReaction(input: $input) {
    ...ReactionFragment
  }
}
```

```graphql
mutation UpdateReaction($input: ReactionInput!) {
  updateReaction(input: $input) {
    ...ReactionFragment

  }
}
```

```graphql
mutation DeleteReaction($reactionId: UUID!) {
  deleteReaction(reactionId: $reactionId) {
    ...ReactionFragment
  }
}
```

> Pas de delete message

### 8.8 ProfilCard — update

`ProfileCardInput` cible: enums `Gender` / `EducationLevel` (section 1). L’API actuelle
(`api/src/graphql/inputs.rs`) expose encore `gender` et `educationLevel` en
`String` jusqu’a alignement schema. Les autres champs en reponse viennent de la
base si deja renseignes.

```graphql
mutation UpdateProfileCard($profile: ProfileCardInput!) {
  updateProfileCard(profile: $profile) {
    ...ProfileCardFragment
  }
}
```

> Pas de delete / create profile card

### 8.9 Medias (page profil)

Cible: `AddMediaInput.mediaType: MediaType!` (section 1). L’API actuelle attend
encore une `String` (`picture`, `video`, `gif`, `audio`).

```graphql
input MediaInput {
  userId: UUID!
  url: String!
  mediaType: MediaType!
  blurRate: Float
  position: Int
}
```

```graphql
mutation AddMedia($input: MediaInput!) {
  addMedia(input: $input) {
    ...MediaFragment
  }
}
```

```graphql
mutation UpdateMedia($input: MediaInput!) {
  updateMedia(input: $input) {
    ...MediaFragment
  }
}
```

```graphql
mutation DeleteMedia($mediaId: UUID!) {
  deleteMedia(mediaId: $mediaId) {
    ...MediaFragment
  }
}
```

### 8.10 Abonnement (aligne `activeSubscription` section 5)

Retour: type `Subscription` (memes champs que `ActiveSubscription`, section 1).
`deleteSubscription` existe dans `MutationRoot` ; `addSubscription` /
`updateSubscription` sont le **contrat cible** (pas encore dans
`api/src/graphql/mutations/mod.rs` — a ajouter avec repo / service).

```graphql
input SubscriptionInput {
  userId: UUID!
  tier: SubscriptionTier!
  billingCycle: BillingCycle!
}

fragment SubscriptionFragment on Subscription {
  id
  userId
  tier
  status
  billingCycle
  expiresAt
  createdAt
}
```

```graphql
mutation AddSubscription($input: SubscriptionInput !) {
  addSubscription(input: $input) {
    ...SubscriptionFragment
  }
}
```

```graphql
mutation UpdateSubscription($input: UpdateSubscriptionInput!) {
  updateSubscription(input: $input) {
    ...SubscriptionFragment
  }
}
```

```graphql
mutation DeleteSubscription($id: UUID!) {
  deleteSubscription(id: $id) {
    ...SubscriptionFragment
  }
}
```

### 8.11 Top picks / quotas

Pas de mutation dediee dans `MutationRoot` pour rafraichir les listes ou les
quotas. Apres une action swipe / like: `createAction` (section 8.5) puis refetch
`getDiscoveryPagination` (section 2), `getTopPicks` (section 6) ou `getQuotas`
(section 7) selon l’ecran. `origin: top_picks` pour les actions depuis la page
top picks.

---

## 9) Recommandations concretes pour ton besoin

- Garder le contrat pagination `items` / `hasNextPage` / `endCursor` sur
`DiscoveryPagination`, `MatchPagination`, `MessagePagination`, etc.
- Faire correspondre les retours de mutation aux types carte (`MatchCard`,
`MessageCard`, `ProfileCard`, …) pour limiter les refetch, ou documenter
explicitement le refetch des queries des sections 2–7.
- Sur `Match`, exposer `lastMessage` (section 3) pour l’apercu liste matchs.
- Resolvers discovery: type `DiscoveryCard` (section 2) pour verification,
medias, abonnement, `isTopPick`.
- Reutiliser cote front les fragments de la section 8 (`MatchCardFragment`,
`MessageFragment` / `MessageCardFragment`, `ProfileCardFragment`, …).

