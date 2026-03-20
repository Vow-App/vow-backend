# Objets GraphQL par page (pagination unifiee type DiscoveryPagination)

Ce document definit une version GraphQL unifiee pour le front:

- Toutes les listes paginees utilisent strictement: `items`, `hasNextPage`, `endCursor`.
- Chaque page expose un set de champs "max affichage" (cartes, detail, metadata UI).
- Les exemples sont alignes avec les types existants dans `api/src/graphql/types/`.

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
  items: [Profile!]!
  hasNextPage: Boolean!
  endCursor: String!
}
```

### Convention proposee pour toutes les pages liste

```graphql
type MatchPagination {
  items: [Match!]!
  hasNextPage: Boolean!
  endCursor: String!
}

type MessagePagination {
  items: [Message!]!
  hasNextPage: Boolean!
  endCursor: String!
}

type TopPickPagination {
  items: [TopPick!]!
  hasNextPage: Boolean!
  endCursor: String!
}
```

> Convention voulue: plus d'objet `edges` dans les contrats front documentes.

---

## 2) Swipe / Discovery (enrichi max affichage)

## Query (version riche)

```graphql
query DiscoveryCandidates($limit: Int, $after: String) {
  discoveryCandidates(limit: $limit, after: $after) {
    items {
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
    hasNextPage
    endCursor
  }
}
```

## Variables exemple

```json
{
  "limit": 20,
  "after": null
}
```

## Champs UI complementaires recommandes (carte discovery complete)

Ces champs sont importants pour une carte complete, mais ne sont pas tous dans
`Profile` actuellement:

- `isVerified` (depuis `User`)
- `mainMedia` + `media` (depuis `mediaForUser`)
- `distanceKm` (derive geoloc viewer/candidat)
- `alreadyActionedByViewer`
- `candidateAlreadyActionedViewer`
- `isTopPick`

Recommandation schema: ajouter un type `DiscoveryCandidateCard` et faire
retourner `DiscoveryPagination.items: [DiscoveryCandidateCard!]!`.

---

## 3) Liste des matchs (pagination style DiscoveryPagination)

## Query (max affichage)

```graphql
query MatchesPagination($userId: UUID!, $limit: Int, $after: String) {
  matchesPagination(userId: $userId, limit: $limit, after: $after) {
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

> `lastMessage` : apercu pour la liste type messagerie. A exposer via resolver
> (dernier message par `match_id`) ou colonnes / vue SQL (voir
> `docs/custom-page-objects-sql-viewsv1.md`).

---

## 4) Conversation (pagination style DiscoveryPagination)

## Query (max affichage)

```graphql
query MessagesPagination($matchId: UUID!, $limit: Int, $after: String) {
  messagesPagination(matchId: $matchId, limit: $limit, after: $after) {
    items {
      id
      match {
        id
        matchScore
        createdAt
        user {
          id
          isVerified
          accountStatus
        }
      }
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
    hasNextPage
    endCursor
  }
}
```

---

## 5) Page profil (tout affichable)

## Query composee (max affichage)

```graphql
query Profile($userId: UUID!) {
  user(id: $userId) {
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
  profile(userId: $userId) {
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
  mediaForUser(userId: $userId) {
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
  activeSubscriptionForUser(userId: $userId) {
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

---

## 6) Page top picks

## Query top picks (max affichage)

```graphql
query TopPicks($userId: UUID!, $limit: Int) {
  suggestedUser {
    id
    email
    phoneNumber
    isVerified
    accountStatus
    location
    createdAt
    updatedAt
  }
  profiles {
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
  media {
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
```

---

## 7) Quota

## Query quota

```graphql
query Quotas($userId: UUID!) {
  discoveryQuotas {
    likesUsedToday
    likesLimit
  }
  topPicksQuotas {
    likesUsedToday
    likesLimit
  }
}
```

---

## 8) Mutations (toutes celles exposees par l'API)

Source de verite code: `api/src/graphql/mutations/mod.rs`. Les noms GraphQL sont en
camelCase (`sendMessage`, `upsertProfile`, ...).

Les selections ci-dessous reprennent la meme logique que les queries du document
(section 3 match, section 4 message, section 5 user / profile / media / abo).
**Note:** les champs imbriques `match { ... }` sur `Message` supposent les memes
resolvers que pour `MessagesPagination` (contrat cible); sinon utiliser
`matchId` / `senderId` exposes par le type `Message` actuel.

### 8.1 Fragment reutilisable — champs message (aligne section 4)

```graphql
fragment MessagePaginationFields on Message {
  id
  match {
    id
    matchScore
    createdAt
    user {
      id
      isVerified
      accountStatus
    }
  }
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

### 8.2 Fragment reutilisable — champs match (aligne section 3)

```graphql
fragment MatchPaginationFields on Match {
  id
  userOneId
  userTwoId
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

### 8.3 Discovery / swipe — actions

`actionType` acceptes: `like`, `pass`, `super_like`, `super_message`, `revert`,
`delete`, `report`, `block`.

`origin` acceptes: `swipe_deck`, `explore`, `top_picks`.

```graphql
mutation CreateAction(
  $actorId: UUID!
  $targetId: UUID!
  $actionType: String!
  $origin: String!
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

### 8.4 Liste des matchs — creer / supprimer un match

```graphql
mutation CreateMatch($input: CreateMatchInput!) {
  createMatch(input: $input) {
    ...MatchPaginationFields
  }
}
```

```graphql
mutation DeleteMatch($matchId: UUID!) {
  deleteMatch(matchId: $matchId) {
    ...MatchPaginationFields
  }
}
```

### 8.5 Conversation — envoyer, editer, supprimer, reaction

```graphql
mutation SendMessage($input: SendMessageInput!) {
  sendMessage(input: $input) {
    ...MessagePaginationFields
  }
}
```

```graphql
mutation EditMessage($input: EditMessageInput!) {
  editMessage(input: $input) {
    ...MessagePaginationFields
  }
}
```

```graphql
mutation DeleteMessage($messageId: UUID!) {
  deleteMessage(messageId: $messageId) {
    ...MessagePaginationFields
  }
}
```

```graphql
mutation AddReaction($input: AddReactionInput!) {
  addReaction(input: $input) {
    messageId
    userId
    emoji
    createdAt
  }
}
```

### 8.6 Profil — upsert / supprimer

`ProfileInput` cote API (`api/src/graphql/inputs.rs`) n'inclut aujourd'hui que:
`fullName`, `bio`, `birthDate`, `gender`, `city`, `country`, `height`, `jobTitle`,
`company`, `school`, `educationLevel`. Les autres champs du type `Profile` en
reponse viennent de la base (ex. `pronoun`, `funFact`, ...) s'ils sont deja
remplis.

```graphql
mutation UpsertProfile($profile: ProfileInput!) {
  upsertProfile(profile: $profile) {
    userId
    fullName
    bio
    birthDate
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
}
```

```graphql
mutation DeleteProfile {
  deleteProfile {
    userId
    fullName
    bio
    birthDate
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
}
```

### 8.7 Medias (page profil)

`mediaType` acceptes: `picture`, `video`, `gif`, `audio`.

```graphql
mutation AddMedia($input: AddMediaInput!) {
  addMedia(input: $input) {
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
}
```

```graphql
mutation DeleteMedia($mediaId: UUID!) {
  deleteMedia(mediaId: $mediaId) {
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
}
```

### 8.8 Compte utilisateur (aligne `user` section 5)

```graphql
mutation UpdateMyEmail($newEmail: String!) {
  updateMyEmail(newEmail: $newEmail) {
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
}
```

```graphql
mutation UpdateMyPhoneNumber($newPhoneNumber: String!) {
  updateMyPhoneNumber(newPhoneNumber: $newPhoneNumber) {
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
}
```

```graphql
mutation UpdateMyLocation($lat: Float!, $lon: Float!) {
  updateMyLocation(lat: $lat, lon: $lon) {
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
}
```

```graphql
mutation ClearMyEmail {
  clearMyEmail {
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
}
```

```graphql
mutation ClearMyPhoneNumber {
  clearMyPhoneNumber {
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
}
```

```graphql
mutation ClearMyLocation {
  clearMyLocation {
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
}
```

### 8.9 Abonnement (aligne `activeSubscriptionForUser` section 5)

```graphql
mutation DeleteSubscription($id: UUID!) {
  deleteSubscription(id: $id) {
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

### 8.10 Top picks / quotas

Pas de mutation dediee `topPicks` ni `quotas` dans `MutationRoot`. Cote discovery /
top picks, utiliser `createAction` avec `origin: top_picks` (section 8.3). Les
quotas sont mis a jour cote serveur lors des actions (likes, etc.), consultables
via la query section 7.

---

## 9) Recommandations concretes pour ton besoin

- Unifier toutes les listes paginees en `*Pagination` (format DiscoveryPagination, sans edges).
- Exposer des resolvers `matchesPagination`, `messagesPagination` et `topPicksPagination`.
- Sur `Match`, exposer `lastMessage` pour l'apercu liste (resolver ou vue SQL, cf. section 3).
- Enrichir `discoveryCandidates` vers un item dedie (`DiscoveryCandidateCard`)
pour inclure toutes les infos de carte (verification, media, distance, flags).
- Ajouter des fragments front pour standardiser les champs max affichage
(ex: `UserMaxFields`, `ProfileMaxFields`, `MessageMaxFields`).

