# Media Service

Le service Media gère l'upload, le stockage, le traitement et la distribution des fichiers médias (photos, vidéos) dans l'application VOW. Il assure la sécurité, l'optimisation et la livraison efficace des contenus.

## Fonctionnalités

- **Upload de fichiers** : Gestion sécurisée des uploads
- **Traitement d'images** : Redimensionnement, optimisation, formats multiples
- **Stockage cloud** : Intégration avec services de stockage (S3, etc.)
- **CDN** : Distribution optimisée des médias
- **Modération** : Vérification automatique du contenu
- **Cache** : Optimisation des performances

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8085`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `AWS_ACCESS_KEY_ID` | Clé d'accès AWS S3 | Oui* |
| `AWS_SECRET_ACCESS_KEY` | Clé secrète AWS S3 | Oui* |
| `S3_BUCKET_NAME` | Nom du bucket S3 | Oui* |
| `S3_REGION` | Région AWS | Oui* |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

*Requis si utilisation de S3

## Endpoints API (à implémenter)

### Upload
- `POST /api/v1/media/upload` - Upload d'un fichier média
- `POST /api/v1/media/batch-upload` - Upload multiple
- `GET /api/v1/media/{media_id}/status` - Statut du traitement

### Gestion
- `GET /api/v1/media/{media_id}` - Récupération d'un média
- `DELETE /api/v1/media/{media_id}` - Suppression d'un média
- `PUT /api/v1/media/{media_id}/metadata` - Mise à jour des métadonnées

### Profils médias
- `GET /api/v1/profiles/{user_id}/media` - Liste des médias d'un profil
- `POST /api/v1/profiles/{user_id}/media/reorder` - Réordonnancement

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Formats supportés

- **Images** : JPEG, PNG, WebP
- **Vidéos** : MP4, MOV (à implémenter)
- **Tailles** : Limite de 10MB par fichier
- **Résolutions** : Génération automatique de thumbnails

## Traitement automatique

1. **Validation** : Vérification du type et de la taille
2. **Optimisation** : Compression et redimensionnement
3. **Thumbnails** : Génération de miniatures
4. **Modération** : Analyse automatique du contenu
5. **Stockage** : Upload vers le stockage définitif

## Sécurité

- **Authentification** : Vérification des droits d'upload
- **Validation** : Contrôle des types de fichiers
- **Quotas** : Limitation par utilisateur
- **Modération** : Détection de contenu inapproprié

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p media
```

## Tests

```bash
# Tests unitaires
cargo test -p media

# Tests d'intégration (nécessite S3/mock)
cargo test -p media --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/media/Dockerfile -t vow/media .
docker run -p 8085:8085 vow/media
```

## Architecture

Le service Media utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache des métadonnées
- **AWS SDK** pour S3
- **Image** crate pour le traitement d'images
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Uploads parallèles** : Traitement asynchrone
- **Cache CDN** : Réduction de la latence
- **Compression** : Optimisation de la bande passante
- **Scalabilité** : Architecture sans état
