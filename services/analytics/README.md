# Analytics Service

Le service Analytics collecte, traite et analyse les données d'utilisation de l'application VOW. Il fournit des insights business, des métriques de performance et des rapports pour l'optimisation du produit et la prise de décision.

## Fonctionnalités

- **Collecte d'événements** : Tracking des interactions utilisateur
- **Métriques temps réel** : KPIs et indicateurs clés
- **Rapports business** : Analyses pour la direction
- **A/B Testing** : Tests et optimisation de fonctionnalités
- **Cohortes** : Analyse comportementale des utilisateurs
- **Data export** : Extraction de données pour BI

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8089`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `CLICKHOUSE_URL` | URL ClickHouse pour analytics | Non |
| `KAFKA_BROKERS` | Brokers Kafka pour ingestion | Non |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

## Endpoints API (à implémenter)

### Collecte d'événements
- `POST /api/v1/events` - Envoi d'événement
- `POST /api/v1/events/batch` - Envoi d'événements en batch

### Métriques
- `GET /api/v1/metrics/dau` - Utilisateurs actifs quotidiens
- `GET /api/v1/metrics/matches` - Nombre de matches
- `GET /api/v1/metrics/revenue` - Revenus
- `GET /api/v1/metrics/retention` - Taux de rétention

### Rapports
- `GET /api/v1/reports/user-behavior` - Rapport comportement utilisateur
- `GET /api/v1/reports/matching-efficiency` - Efficacité du matching
- `GET /api/v1/reports/revenue-analysis` - Analyse des revenus

### Cohortes
- `GET /api/v1/cohorts/{cohort_id}` - Analyse d'une cohorte
- `POST /api/v1/cohorts` - Création d'une cohorte

### A/B Testing
- `POST /api/v1/experiments` - Création d'un test A/B
- `GET /api/v1/experiments/{experiment_id}/results` - Résultats du test

### Export
- `POST /api/v1/export` - Export de données
- `GET /api/v1/export/{export_id}/status` - Statut de l'export

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Événements trackés

### Interactions utilisateur
- **App opens** : Ouvertures d'application
- **Profile views** : Consultations de profils
- **Matches** : Créations de matches
- **Messages** : Envois de messages
- **Swipes** : Actions de swipe

### Business metrics
- **Subscriptions** : Achats d'abonnements
- **Payments** : Transactions financières
- **Retention** : Fidélisation utilisateur
- **Engagement** : Niveau d'activité

### Performance
- **Load times** : Temps de chargement
- **Error rates** : Taux d'erreur
- **API latency** : Latence des services

## Architecture de données

### Ingestion
- **Kafka** : Stream d'événements temps réel
- **API REST** : Ingestion directe
- **Webhooks** : Événements externes

### Stockage
- **PostgreSQL** : Données structurées
- **ClickHouse** : Analytics haute performance
- **Redis** : Cache et agrégats temps réel

### Traitement
- **Stream processing** : Analyse en temps réel
- **Batch processing** : Calculs périodiques
- **ETL** : Transformation des données

## Privacy et conformité

- **Anonymisation** : Données personnelles masquées
- **Consentement** : Tracking basé sur l'accord utilisateur
- **RGPD compliant** : Droit à l'effacement et portabilité
- **Audit** : Traçabilité des accès aux données

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p analytics
```

## Tests

```bash
# Tests unitaires
cargo test -p analytics

# Tests d'intégration (nécessite bases de données)
cargo test -p analytics --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/analytics/Dockerfile -t vow/analytics .
docker run -p 8089:8089 vow/analytics
```

## Base de données

Le service utilise plusieurs systèmes :
- **PostgreSQL** : Métadonnées et configurations
- **ClickHouse** : Données d'analytics haute performance
- **Redis** : Cache des métriques temps réel

## Architecture

Le service Analytics utilise :
- **Axum** pour le framework web
- **SQLx** pour PostgreSQL
- **ClickHouse** pour les analytics
- **Kafka** pour l'ingestion d'événements
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Ingestion massive** : Millions d'événements/jour
- **Requêtes rapides** : Analyses en temps réel
- **Stockage efficace** : Compression et indexation
- **Scalabilité** : Architecture distribuée

## Outils et intégrations

- **Grafana** : Tableaux de bord et visualisations
- **Metabase** : Business intelligence
- **Amplitude/Mixpanel** : Analytics produit
- **Google Analytics** : Web analytics
