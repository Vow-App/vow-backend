# Moderation Service

Le service Moderation assure la sécurité et la qualité du contenu dans l'application VOW. Il détecte et gère les contenus inappropriés, les comportements abusifs et maintient un environnement sûr pour tous les utilisateurs.

## Fonctionnalités

- **Modération de contenu** : Analyse automatique des photos et textes
- **Détection d'abus** : Identification des comportements suspects
- **Signalements** : Gestion des rapports utilisateur
- **Filtres de sécurité** : Validation des contenus avant publication
- **Actions modératrices** : Suspension, bannissement, avertissements
- **Analytics** : Métriques de sécurité et d'incidents

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8088`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `MODERATION_API_KEY` | Clé API service de modération externe | Non |
| `AWS_ACCESS_KEY_ID` | Clé AWS pour Rekognition | Non |
| `AWS_SECRET_ACCESS_KEY` | Secret AWS pour Rekognition | Non |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Modération de contenu
- `POST /api/v1/moderation/analyze` - Analyse d'un contenu
- `GET /api/v1/moderation/{content_id}/status` - Statut de modération
- `PUT /api/v1/moderation/{content_id}/review` - Revue manuelle

### Signalements
- `POST /api/v1/reports` - Création d'un signalement
- `GET /api/v1/reports` - Liste des signalements (admin)
- `PUT /api/v1/reports/{report_id}/resolve` - Résolution d'un signalement

### Actions modératrices
- `POST /api/v1/moderation/actions/warn` - Avertissement utilisateur
- `POST /api/v1/moderation/actions/suspend` - Suspension temporaire
- `POST /api/v1/moderation/actions/ban` - Bannissement permanent

### Règles et politiques
- `GET /api/v1/policies` - Récupération des règles
- `PUT /api/v1/policies/{policy_id}` - Mise à jour des politiques

### Analytics
- `GET /api/v1/analytics/reports` - Statistiques des signalements
- `GET /api/v1/analytics/violations` - Types de violations

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Types de modération

### Automatique
- **IA/ML** : Détection d'images inappropriées
- **Filtrage de texte** : Mots-clés et expressions
- **Analyse comportementale** : Patterns suspects
- **Vérification d'âge** : Contenu adulte

### Manuelle
- **Revue humaine** : Validation par modérateurs
- **Escalade** : Cas complexes nécessitant expertise
- **Appels** : Système de révision des décisions

### Préventive
- **Filtres proactifs** : Blocage avant publication
- **Quotas** : Limitation des actions suspectes
- **Vérifications** : Authentification et validation

## Intégrations

### AWS Rekognition
- **Détection d'images** : Contenu explicite, violence
- **Modération vidéo** : Analyse de séquences
- **Reconnaissance faciale** : Vérification d'identité

### Services externes
- **Perspective API** : Analyse de toxicité du texte
- **PhotoDNA** : Détection d'exploitation enfantine
- **Custom ML models** : Modèles d'IA spécialisés

## Workflows de modération

1. **Upload** : Analyse automatique immédiate
2. **Signalement** : Revue prioritaire
3. **Monitoring** : Surveillance continue
4. **Action** : Application des sanctions
5. **Suivi** : Audit et métriques

## Sécurité et confidentialité

- **Chiffrement** : Données sensibles protégées
- **Accès contrôlé** : Permissions par rôle
- **Audit trails** : Historique complet des actions
- **RGPD compliant** : Gestion des données personnelles

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p moderation
```

## Tests

```bash
# Tests unitaires
cargo test -p moderation

# Tests d'intégration (nécessite services externes)
cargo test -p moderation --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/moderation/Dockerfile -t vow/moderation .
docker run -p 8088:8088 vow/moderation
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `moderation_queue` - Contenus en attente de modération
- `reports` - Signalements utilisateur
- `moderation_actions` - Actions prises
- `moderation_policies` - Règles de modération

## Architecture

Le service Moderation utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour les files de modération
- **AWS SDK** pour Rekognition
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Analyse temps réel** : Modération synchrone des uploads
- **Traitement en batch** : Analyse asynchrone en arrière-plan
- **Scalabilité** : Gestion de milliers de contenus/minute
- **Fiabilité** : Retry automatique et circuit breakers
