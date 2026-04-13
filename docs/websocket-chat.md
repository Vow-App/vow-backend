# Chat temps réel (WebSocket)

L’API expose un endpoint WebSocket pour recevoir les **nouveaux messages** d’un match sans polling. L’envoi de messages reste la mutation GraphQL **`sendMessage`** (source de vérité en base).

## Endpoint

- **URL** : `GET /ws` (même origine que l’API HTTP, ex. `ws://localhost:3000/ws`)
- **Protocole** : WebSocket, messages **texte JSON**

## Authentification

Le handshake doit fournir un JWT RS256 valide (même émetteur / audience que le reste de l’API) :

1. **Query** : `ws://…/ws?token=<jwt>` (pratique côté navigateur)
2. **Header** : `Authorization: Bearer <jwt>`

Si `JWT_JWKS_URL` n’est pas configuré ou si le token est absent/invalide, le serveur répond **401** au handshake WebSocket (pas d’upgrade). Une requête HTTP **GET** sur `/ws` **sans** en-têtes WebSocket (`Connection`, `Upgrade`, `Sec-WebSocket-Key`, …) est rejetée par Axum avec **400** avant l’auth.

## Abonnement à un match

Après connexion, le client envoie **une première frame texte** JSON :

```json
{ "type": "subscribe", "match_id": "uuid-du-match" }
```

Le serveur vérifie que l’utilisateur du JWT est bien `user_one_id` ou `user_two_id` du match. Réponses possibles :

**Succès**

```json
{ "type": "subscribed", "match_id": "…" }
```

**Erreur**

```json
{ "type": "error", "code": "forbidden", "message": "not a participant of this match" }
```

ou `invalid_frame` si le JSON attendu n’est pas reçu en premier.

Ensuite, le serveur pousse les événements (voir ci-dessous). Les autres frames client (hors ping) reçoivent une erreur `unsupported`.

## Réception des messages

Après une mutation GraphQL `sendMessage` réussie, le serveur diffuse sur la room du match :

```json
{
  "type": "new_message",
  "match_id": "…",
  "message": { … }
}
```

L’objet `message` reprend les champs persistés (`vow.messages`), au format JSON (types domaine, ex. `content_type`).

## Limitations (MVP)

- **Une instance API** : le hub est en mémoire. Pour plusieurs replicas, prévoir **Redis pub/sub** (ou équivalent) devant le même contrat d’événements.
- Pas d’envoi de texte via WebSocket : uniquement **subscribe + push** ; utiliser **`sendMessage`** pour écrire.
- Pas de `typing` / `vu` / présence dans cette version (extensions possibles).

## Exemple minimal (navigateur)

```javascript
const token = "…"; // JWT access
const matchId = "…";
const ws = new WebSocket(`ws://localhost:3000/ws?token=${encodeURIComponent(token)}`);
ws.onopen = () => {
  ws.send(JSON.stringify({ type: "subscribe", match_id: matchId }));
};
ws.onmessage = (ev) => {
  const msg = JSON.parse(ev.data);
  if (msg.type === "new_message") console.log(msg.message);
};
```

## Tests

- `cargo test -p api websocket_receives_new_message_after_graphql_send` — avec `DATABASE_URL` et Postgres migré : client WS abonné reçoit `new_message` après `sendMessage` GraphQL (sinon le test se termine immédiatement sans échec, comme les autres tests DB du crate).
