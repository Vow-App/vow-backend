# Profile Service

Le service Profile gère les profils utilisateur dans l'application VOW. Il permet aux utilisateurs de créer, modifier et consulter leurs profils, incluant les informations personnelles, photos, préférences et paramètres de visibilité.

## Fonctionnalités

- **Gestion des profils** : Création et modification des profils utilisateur
- **Photos de profil** : Upload et gestion des photos
- **Préférences** : Paramètres de matching et de visibilité
- **Validation des données** : Vérification des informations saisies
- **Privacy** : Contrôle de la visibilité des informations

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8082`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Profils
- `GET /api/v1/profiles/{user_id}` - Récupération d'un profil
- `PUT /api/v1/profiles/{user_id}` - Mise à jour d'un profil
- `POST /api/v1/profiles/{user_id}/photos` - Upload d'une photo
- `DELETE /api/v1/profiles/{user_id}/photos/{photo_id}` - Suppression d'une photo

### Préférences
- `GET /api/v1/profiles/{user_id}/preferences` - Récupération des préférences
- `PUT /api/v1/profiles/{user_id}/preferences` - Mise à jour des préférences

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p profile
```

## Tests

```bash
# Tests unitaires
cargo test -p profile

# Tests d'intégration (nécessite une base de données)
cargo test -p profile --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/profile/Dockerfile -t vow/profile .
docker run -p 8082:8082 vow/profile
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `profiles` - Informations principales des profils
- `profile_photos` - Photos des utilisateurs
- `profile_preferences` - Préférences de matching

## Architecture

Le service Profile utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité
- **Validator** pour la validation des données

## Développement

### Structure du projet
```
services/profile/
├── src/
│   ├── main.rs              # Point d'entrée
│   ├── models.rs            # Modèles de données
│   ├── handlers.rs          # Gestionnaires HTTP
│   ├── repository.rs        # Accès aux données
│   └── validation.rs        # Validation des données
├── Cargo.toml               # Dépendances
├── Dockerfile               # Configuration Docker
├── openapi.yaml             # Spécification API
└── README.md               # Documentation
```

### Modèle de données

```rust
struct Profile {
    user_id: Uuid,
    display_name: String,
    bio: Option<String>,
    age: Option<i32>,
    location: Option<String>,
    photos: Vec<Photo>,
    preferences: Preferences,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}
```
