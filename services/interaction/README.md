# Interaction Service

Le service Interaction gère toutes les interactions sociales entre utilisateurs dans l'application VOW : likes, passes, super likes, blocages, et signaux de modération.

## Fonctionnalités

- **Likes et passes** : Système de swipe classique
- **Super likes** : Likes premium avec notification spéciale
- **Blocage** : Prévention des interactions indésirables
- **Historique** : Suivi des interactions passées
- **Modération** : Signalement de contenu inapproprié

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8084`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Interactions
- `POST /api/v1/interactions/like` - Liker un profil
- `POST /api/v1/interactions/pass` - Passer un profil
- `POST /api/v1/interactions/super-like` - Super liker un profil
- `GET /api/v1/interactions/{user_id}/history` - Historique des interactions

### Blocage
- `POST /api/v1/interactions/block` - Bloquer un utilisateur
- `DELETE /api/v1/interactions/block/{blocked_user_id}` - Débloquer
- `GET /api/v1/interactions/{user_id}/blocked` - Liste des utilisateurs bloqués

### Modération
- `POST /api/v1/interactions/report` - Signaler un profil
- `GET /api/v1/interactions/reports` - Liste des signalements (admin)

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Règles métier

- **Like mutuel** : Création d'un match
- **Super like** : Notification push immédiate
- **Blocage** : Visibilité mutuelle supprimée
- **Signalement** : Revue par l'équipe de modération

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p interaction
```

## Tests

```bash
# Tests unitaires
cargo test -p interaction

# Tests d'intégration (nécessite une base de données)
cargo test -p interaction --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/interaction/Dockerfile -t vow/interaction .
docker run -p 8084:8084 vow/interaction
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `actions` - Likes, passes, super likes
- `matches` - Couples matchés
- `blocked_contacts` - Utilisateurs bloqués

## Architecture

Le service Interaction utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache et les files d'attente
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Écritures fréquentes** : Gestion des interactions en temps réel
- **Lectures optimisées** : Cache des états d'interaction
- **Notifications temps réel** : Intégration avec le service notification
