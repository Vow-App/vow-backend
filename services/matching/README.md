# Matching Service

Le service Matching est le cœur de l'algorithme de matching de l'application VOW. Il analyse les profils utilisateur, applique les préférences et les filtres, et génère des suggestions de compatibilité entre utilisateurs.

## Fonctionnalités

- **Algorithme de matching** : Calcul de compatibilité entre profils
- **Suggestions personnalisées** : Recommandations basées sur les préférences
- **Filtres avancés** : Application des critères de recherche
- **Scoring en temps réel** : Mise à jour des scores de matching
- **Top picks** : Sélection des meilleurs profils

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8083`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Matching
- `GET /api/v1/matches/suggestions/{user_id}` - Suggestions de profils
- `GET /api/v1/matches/{user_id1}/{user_id2}` - Score de compatibilité
- `POST /api/v1/matches/{user_id}/refresh` - Recalcul des suggestions

### Top Picks
- `GET /api/v1/top-picks/{user_id}` - Top picks personnalisés
- `POST /api/v1/top-picks/{user_id}/refresh` - Actualisation des top picks

### Filtres
- `GET /api/v1/filters/{user_id}` - Récupération des filtres
- `PUT /api/v1/filters/{user_id}` - Mise à jour des filtres

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Algorithme de Matching

L'algorithme prend en compte plusieurs facteurs :

1. **Préférences explicites** : Âge, localisation, intérêts
2. **Comportement** : Likes, passes, interactions
3. **Compatibilité** : Analyse des profils similaires
4. **Popularité** : Facteur de viralité et d'engagement
5. **Filtres premium** : Critères avancés pour utilisateurs premium

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p matching
```

## Tests

```bash
# Tests unitaires
cargo test -p matching

# Tests d'intégration (nécessite une base de données)
cargo test -p matching --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/matching/Dockerfile -t vow/matching .
docker run -p 8083:8083 vow/matching
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `matches` - Scores de compatibilité
- `top_picks` - Sélections premium
- `discovery_filters` - Filtres de recherche
- `premium_filters` - Filtres avancés

## Architecture

Le service Matching utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache des calculs
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Calculs en batch** : Traitement nocturne des suggestions
- **Cache intelligent** : Réduction des recalculs inutiles
- **Indexation** : Requêtes optimisées sur les profils
- **Scalabilité horizontale** : Possibilité de déployer plusieurs instances

## Développement

### Structure du projet
```
services/matching/
├── src/
│   ├── main.rs              # Point d'entrée
│   ├── algorithm.rs         # Logique de matching
│   ├── scorer.rs            # Calcul des scores
│   ├── filters.rs           # Gestion des filtres
│   └── handlers.rs          # API endpoints
├── Cargo.toml               # Dépendances
├── Dockerfile               # Configuration Docker
├── openapi.yaml             # Spécification API
└── README.md               # Documentation
```
