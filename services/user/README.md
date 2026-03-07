# User Service

Le service User est un service de base qui fournit des fonctionnalités liées à la gestion des utilisateurs dans l'application VOW. Il sert de point d'entrée pour les opérations utilisateur et peut être étendu avec des fonctionnalités supplémentaires.

## Fonctionnalités

- **Point d'entrée utilisateur** : Endpoint de base pour les opérations utilisateur
- **Monitoring** : Endpoints de santé et métriques
- **Observabilité** : Logs et métriques intégrés

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8081`) | Oui |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

### API Utilisateur
- `GET /api/v1/` - Endpoint de base qui retourne "user"

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p user
```

## Tests

```bash
# Tests unitaires
cargo test -p user
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/user/Dockerfile -t vow/user .
docker run -p 8081:8081 vow/user
```

## Architecture

Le service User utilise :
- **Axum** pour le framework web
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité
- **Prometheus** pour les métriques

## Développement

### Structure du projet
```
services/user/
├── src/
│   └── main.rs          # Point d'entrée principal
├── Cargo.toml           # Dépendances Rust
├── Dockerfile           # Configuration Docker
├── openapi.yaml         # Spécification API (à compléter)
└── README.md           # Cette documentation
```

### Ajouter de nouvelles fonctionnalités

Pour étendre le service User :

1. Ajouter les routes dans `src/main.rs`
2. Mettre à jour `openapi.yaml` avec la nouvelle API
3. Ajouter les tests correspondants
4. Mettre à jour cette documentation
