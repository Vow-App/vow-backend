# Messaging Gateway Service

Le service Messaging Gateway gère les connexions WebSocket en temps réel pour la messagerie de l'application VOW. Il agit comme un proxy entre les clients mobiles/web et le système de messagerie, assurant la livraison instantanée des messages.

## Fonctionnalités

- **Connexions WebSocket** : Communication bidirectionnelle temps réel
- **Presence** : Statut en ligne/hors ligne des utilisateurs
- **Typing indicators** : Indicateurs de saisie en temps réel
- **Load balancing** : Distribution des connexions
- **Reconnexion automatique** : Gestion des déconnexions
- **Sécurité** : Authentification et autorisation des connexions

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP/WebSocket (ex: `0.0.0.0:8090`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `KAFKA_BROKERS` | Brokers Kafka pour les événements | Non |
| `JWT_SECRET` | Secret pour validation JWT | Oui |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Protocoles supportés

### WebSocket
- **Connexion** : `ws://host:port/ws?token=jwt_token`
- **Authentification** : Token JWT dans les query parameters
- **Heartbeat** : Pings/pongs pour maintenir la connexion
- **Reconnexion** : Gestion automatique des déconnexions

### Événements

#### Messages sortants (Serveur → Client)
```json
{
  "type": "message",
  "data": {
    "id": "msg_123",
    "conversation_id": "conv_456",
    "sender_id": "user_789",
    "content": "Hello!",
    "timestamp": "2024-01-01T12:00:00Z"
  }
}
```

#### Messages entrants (Client → Serveur)
```json
{
  "type": "send_message",
  "data": {
    "conversation_id": "conv_456",
    "content": "Hello back!",
    "message_type": "text"
  }
}
```

#### Autres événements
- `typing_start` / `typing_stop` - Indicateurs de saisie
- `presence_update` - Changement de statut
- `message_read` - Confirmation de lecture
- `error` - Erreurs et notifications

## Architecture

### Connexion Management
- **Authentication** : Validation JWT à la connexion
- **Session tracking** : Suivi des connexions actives par utilisateur
- **Connection pooling** : Gestion optimale des ressources
- **Health checks** : Monitoring des connexions

### Message Routing
- **Direct messaging** : Routage vers utilisateurs connectés
- **Offline queuing** : Mise en file pour utilisateurs déconnectés
- **Broadcast** : Diffusion à tous les membres d'une conversation
- **Filtering** : Routage intelligent basé sur les préférences

### Scalabilité
- **Horizontal scaling** : Plusieurs instances derrière un load balancer
- **Sticky sessions** : Maintien de connexion sur la même instance
- **Shared state** : Redis pour l'état partagé entre instances
- **Kafka integration** : Événements cross-instances

## Sécurité

- **WSS** : WebSocket sécurisé (WSS) en production
- **Token validation** : Vérification JWT à chaque connexion
- **Rate limiting** : Protection contre les abus
- **Input sanitization** : Validation et nettoyage des messages
- **Audit logging** : Traçabilité complète des connexions

## Performance

- **Low latency** : Délai < 100ms pour les messages
- **High throughput** : Support de milliers de connexions simultanées
- **Memory efficient** : Gestion optimisée de la mémoire
- **CPU optimized** : Traitement asynchrone des messages

## Monitoring

### Métriques
- **Active connections** : Nombre de connexions actives
- **Messages per second** : Débit de messages
- **Connection duration** : Durée moyenne des sessions
- **Error rates** : Taux d'erreur des connexions

### Health checks
- `GET /healthz` - Santé du service
- `GET /readyz` - Prêt à recevoir des connexions
- `GET /metrics` - Métriques Prometheus

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p messaging-gateway
```

## Tests

```bash
# Tests unitaires
cargo test -p messaging-gateway

# Tests d'intégration (nécessite WebSocket client)
cargo test -p messaging-gateway --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/messaging/gateway/Dockerfile -t vow/messaging-gateway .
docker run -p 8090:8090 vow/messaging-gateway
```

## Architecture technique

Le service Messaging Gateway utilise :
- **Axum** pour le framework web
- **Tokio Tungstenite** pour WebSocket
- **Redis** pour le cache et pub/sub
- **Kafka** pour les événements asynchrones
- **SQLx** pour les métadonnées
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Intégrations

- **Messaging API** : API REST complémentaire
- **Identity Service** : Validation des tokens JWT
- **Analytics Service** : Tracking des événements
- **Moderation Service** : Filtrage des messages

## Haute disponibilité

- **Redondance** : Déploiement multi-instances
- **Load balancing** : Distribution automatique des connexions
- **Failover** : Reprise automatique en cas de panne
- **Backpressure** : Gestion de la surcharge
