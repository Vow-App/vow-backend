---
title: "[P1] Messagerie temps réel (WebSocket)"
labels: "priority:P1,epic:messaging,backend"
epic: "#19"
---

**Epic:** #19 [Epic] Expérience — Temps réel & Notifications (P1)

## Contexte

Le README mentionne un chat temps réel avec WebSocket, mais l’API ne propose que des requêtes GraphQL/REST. Aucun WebSocket dans le code actuel. Sans temps réel, l’expérience chat est dégradée (polling ou refresh manuel).

## User story

**En tant qu’** utilisateur dans une conversation (match),  
**je veux** recevoir les nouveaux messages en temps réel sur une connexion WebSocket,  
**afin de** ne pas avoir à rafraîchir ou poller pour voir les réponses.

## Règles métier

- Connexion WebSocket **authentifiée (JWT)** : l’utilisateur ne peut recevoir/envoyer que pour ses propres matches.
- **Rooms par `match_id`** : chaque canal correspond à un match ; seuls les deux participants peuvent être dans la room.
- Après **persistance** d’un message (mutation GraphQL existante ou handler WS), broadcast du message à toutes les connexions actives des deux participants pour ce `match_id`.
- Optionnel : indicateurs « typing », « vu », présence en ligne (heartbeat).

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Implémentation** | Soit extension de l’API Axum (axum WebSocket), soit service dédié (messaging-websocket) avec Redis pub/sub pour multi-instances. |
| **Auth** | JWT passé en query string ou dans un premier message ; validation et association connection → user_id. |
| **Protocole** | JSON frames, ex. `{ "type": "message", "match_id": "...", "body": "..." }` pour envoi ; `{ "type": "new_message", "message": { ... } }` pour réception. Ou réutilisation du format GraphQL subscription si migration vers GraphQL subscriptions. |
| **Persistance** | Conserver l’envoi de message via la mutation GraphQL existante `send_message` pour une seule source de vérité ; le handler WebSocket peut soit appeler MessageService soit uniquement faire le broadcast après réception d’un événement (pub/sub après écriture en base). |

## Livrables (checklist)

- [ ] Endpoint WebSocket (ex. `WS /ws` ou `WS /graphql/ws`) avec authentification JWT.
- [ ] Gestion des rooms par match_id et broadcast des nouveaux messages aux bons clients.
- [ ] Documentation (connexion, format des frames, exemples).
- [ ] Tests : connexion avec JWT, envoi d’un message (via mutation ou WS), réception par l’autre participant.

## Critères d’acceptation

- [ ] Un utilisateur connecté en WebSocket reçoit en temps réel les messages envoyés dans un match dont il fait partie, sans avoir à rafraîchir ou poller.

## Références

- Roadmap : § 5.3
- Risque : en multi-instances, prévoir Redis pub/sub pour broadcaster entre instances.
