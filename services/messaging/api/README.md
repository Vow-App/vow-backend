# Messaging API Service

Le service Messaging API fournit l'interface REST pour la messagerie en temps réel dans l'application VOW. Il gère l'envoi, la réception et la gestion des messages entre utilisateurs matchés.

## Fonctionnalités

- **Envoi de messages** : Text, images, emojis
- **Conversations** : Gestion des threads de discussion
- **Messages lus/non lus** : Statut de lecture
- **Réactions** : Likes et réponses aux messages
- **Modération** : Filtrage et validation des contenus
- **Historique** : Archivage et recherche des messages

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8085`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `KAFKA_BROKERS` | Brokers Kafka pour les événements | Non |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Messages
- `POST /api/v1/messages` - Envoi d'un message
- `GET /api/v1/conversations/{conversation_id}/messages` - Liste des messages
- `PUT /api/v1/messages/{message_id}/read` - Marquer comme lu
- `DELETE /api/v1/messages/{message_id}` - Suppression d'un message

### Conversations
- `GET /api/v1/conversations` - Liste des conversations
- `GET /api/v1/conversations/{conversation_id}` - Détails d'une conversation
- `PUT /api/v1/conversations/{conversation_id}` - Mise à jour conversation

### Réactions
- `POST /api/v1/messages/{message_id}/reactions` - Ajouter une réaction
- `DELETE /api/v1/messages/{message_id}/reactions/{reaction_id}` - Supprimer une réaction

### Recherche
- `GET /api/v1/messages/search` - Recherche dans les messages
- `GET /api/v1/conversations/search` - Recherche de conversations

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Types de messages

### Texte
- **Messages simples** : Texte brut avec emojis
- **Messages formatés** : Support Markdown basique
- **Liens** : Détection et prévisualisation automatique

### Médias
- **Images** : Upload et optimisation automatique
- **Vidéos** : Support des formats courants
- **Audio** : Messages vocaux (à implémenter)

### Système
- **Notifications** : Messages automatiques (match, etc.)
- **Status** : Messages de statut (typing, etc.)
- **Actions** : Messages d'action (block, report)

## Architecture temps réel

### WebSocket (via Gateway)
- **Connexions persistantes** : Communication bidirectionnelle
- **Événements temps réel** : Messages instantanés
- **Presence** : Statut en ligne/hors ligne
- **Typing indicators** : Indicateurs de saisie

### HTTP REST
- **API classique** : Pour les clients ne supportant pas WebSocket
- **Polling** : Récupération périodique des messages
- **Push notifications** : Intégration avec le service notification

## Sécurité et modération

- **Authentification** : Vérification JWT obligatoire
- **Autorisation** : Uniquement entre utilisateurs matchés
- **Filtrage** : Détection de contenu inapproprié
- **Rate limiting** : Protection contre le spam
- **Audit** : Logs complets des messages

## Performance

- **Cache Redis** : Messages récents et métadonnées
- **Indexation** : Recherche rapide dans les messages
- **Pagination** : Chargement progressif des conversations
- **Compression** : Optimisation de la bande passante

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p messaging-api
```

## Tests

```bash
# Tests unitaires
cargo test -p messaging-api

# Tests d'intégration (nécessite base de données)
cargo test -p messaging-api --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/messaging/api/Dockerfile -t vow/messaging-api .
docker run -p 8085:8085 vow/messaging-api
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `messages` - Contenu des messages
- `conversations` - Threads de discussion
- `message_reactions` - Réactions aux messages
- `message_attachments` - Pièces jointes

## Architecture

Le service Messaging API utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache et les files
- **Kafka** pour les événements temps réel
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Intégrations

- **Messaging Gateway** : Pour les connexions WebSocket
- **Media Service** : Pour les pièces jointes
- **Moderation Service** : Pour le filtrage de contenu
- **Notification Service** : Pour les push notifications
