# VOW Backend 🏆

> **VOW** - *Where Connections Begin*

Un backend moderne et scalable pour une application de rencontre, construit avec Rust et une architecture de microservices. VOW offre une expérience de matching intelligente avec des fonctionnalités premium, de la modération avancée et des analytics complets.

## 🌟 Fonctionnalités principales

### 🤝 Matching intelligent
- **Algorithme de compatibilité** avancé basé sur les préférences et le comportement
- **Suggestions personnalisées** en temps réel
- **Super likes** et **boosts** pour augmenter la visibilité
- **Filtres premium** pour les utilisateurs abonnés

### 💬 Messagerie temps réel
- **Chat instantané** avec WebSocket
- **Messages texte, images et emojis**
- **Indicateurs de saisie** et statut en ligne
- **Modération automatique** du contenu

### 🔒 Sécurité et confidentialité
- **Authentification JWT** robuste
- **Chiffrement end-to-end** des données sensibles
- **Modération IA** pour la sécurité du contenu
- **RGPD compliant** avec contrôle des données

### 📊 Analytics et insights
- **Métriques temps réel** sur l'engagement utilisateur
- **A/B testing** pour l'optimisation produit
- **Rapports business** complets
- **Cohortes d'utilisateurs** pour l'analyse comportementale

### 💳 Monétisation
- **Abonnements premium** (Premium, Premium Plus)
- **Intégration Stripe/PayPal**
- **Gestion des paiements** et facturation automatique
- **Analytics de revenus**

## 🏗️ Architecture

### Architecture de microservices
```
┌─────────────────┐    ┌─────────────────┐    ┌─────────────────┐
│   Mobile/Web    │────│  API Gateway    │────│  Microservices  │
│    Clients      │    │  (Traefik)      │    │                 │
└─────────────────┘    └─────────────────┘    └─────────────────┘
                                                        │
                    ┌───────────────────────────────────┼───────────────────────────────────┐
                    │                                   │                                   │
            ┌──────────────┐                    ┌──────────────┐                    ┌──────────────┐
            │  Identity    │                    │   Profile     │                    │   Matching    │
            │  Service     │                    │   Service     │                    │   Service     │
            └──────────────┘                    └──────────────┘                    └──────────────┘
                    │                                   │                                   │
            ┌──────────────┐                    ┌──────────────┐                    ┌──────────────┐
            │ Interaction  │                    │    Media      │                    │ Notification │
            │  Service     │                    │   Service     │                    │  Service     │
            └──────────────┘                    └──────────────┘                    └──────────────┘
                    │                                   │                                   │
            ┌──────────────┐                    ┌──────────────┐                    ┌──────────────┐
            │ Subscription │                    │ Moderation   │                    │  Analytics   │
            │  Service     │                    │  Service     │                    │  Service     │
            └──────────────┘                    └──────────────┘                    └──────────────┘
                    │                                   │                                   │
            ┌──────────────┐                    ┌──────────────┐                    ┌──────────────┐
            │ Messaging    │                    │ Messaging    │                    │     User      │
            │    API       │                    │  Gateway     │                    │   Service     │
            └──────────────┘                    └──────────────┘                    └──────────────┘
```

### Technologies utilisées

#### Backend
- **Rust** - Langage de programmation principal
- **Axum** - Framework web asynchrone
- **Tokio** - Runtime asynchrone
- **SQLx** - ORM pour PostgreSQL
- **Redis** - Cache et stockage de sessions

#### Base de données
- **PostgreSQL** - Base de données principale
- **PostGIS** - Extension pour les données géographiques
- **Redis** - Cache et files d'attente

#### Observabilité
- **OpenTelemetry** - Collecte de métriques et traces
- **Prometheus** - Stockage et interrogation des métriques
- **Grafana** - Tableaux de bord et visualisations
- **Jaeger** - Traçage distribué

#### Infrastructure
- **Docker** - Conteneurisation
- **Kubernetes** - Orchestration (en production)
- **Traefik** - Reverse proxy et load balancing
- **MinIO** - Stockage objet compatible S3

## 🚀 Démarrage rapide

### Prérequis

- **Rust** (version stable) : `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Docker & Docker Compose** : [Installation](https://docs.docker.com/get-docker/)
- **sqlx-cli** : `cargo install sqlx-cli --no-default-features --features postgres`

### Installation

1. **Cloner le repository**
   ```bash
   git clone https://github.com/your-org/vow-backend.git
   cd vow-backend
   ```

2. **Configuration de l'environnement**
   ```bash
   cp .env.example .env
   # Éditer .env avec vos valeurs
   ```

3. **Démarrer l'infrastructure**
   ```bash
   make dev
   # ou
   docker-compose up -d postgres redis minio prometheus grafana
   ```

4. **Migration de la base de données**
   ```bash
   make migrate
   ```

5. **Lancer les services**
   - **API + Identity** (recommandé pour tester l’auth) : ouvrir **deux terminaux** à la racine du projet.
   ```bash
   # Terminal 1 — API GraphQL (port 3000)
   cargo run -p api

   # Terminal 2 — Identity (port 8080) — Login/Signup/Logout
   cargo run -p identity
   ```
   - Redis doit être démarré pour Identity (ex. `docker run -d -p 6379:6379 redis:alpine`).
   - Autres services (optionnels) : `cargo run -p user`, `cargo run -p profile`, etc.

### Tests

```bash
# Tests unitaires (workspace complet)
make test              # alias pour cargo test --workspace

# Tests d'intégration (nécessite DB/Redis)
cargo test --features integration

# Tests de charge (nécessite k6)
make load-test
```

## ✅ CI & qualité

Le repo est livré avec une **CI GitHub Actions** orientée qualité, perfs et sécurité :

- `.github/workflows/ci.yml` — **pipeline principal (push sur main)**  
  - `lint_test` :  
    - `cargo fmt --all -- --check`  
    - `cargo clippy --workspace --all-targets --all-features -- -D warnings`  
    - `cargo nextest run --workspace` (ou `cargo test --workspace`)  
    - `cargo llvm-cov … --fail-under-lines 70` (seuil de 70 % de couverture minimale).  
  - `trivy` : scan de vulnérabilités (OS + libs) avec **échec** si CRITICAL/HIGH.  
  - `docker_build` : build Docker de **tous les services** (`identity`, `user`, `profile`, `matching`, etc.) avec cache Buildx.  
  - `trivy-image` : scan des images Docker `vow/api:ci` et `vow/identity:ci`.  
  - `gitleaks` : détection de secrets (service_role Supabase, clés, etc.) dans le repo.  
  - Optimisation : les push qui ne touchent que la doc (`*.md`) ou `postman/**` ne déclenchent pas ce workflow.

- `.github/workflows/ci-graphql.yml` — **CI GraphQL / DB sur PR**  
  - `graphql-check` : CI rapide déclenchée quand `api/**` ou `db/**` changent.  
  - `service-tests` : matrice de tests par package (`api`, `identity`, `user`, `media`, …) avec Postgres + Redis, **dynamiquement réduite aux services réellement modifiés** dans la PR.  
  - `trivy-api` : scan Trivy ciblé sur le dossier `api/`.  
  - `gitleaks-pr` : scan de secrets sur chaque PR.  
  - `lint_openapi` : lint des specs `services/**/openapi.yaml` avec `openapi-cli`.  
  - `lint_postman_resources` : validation YAML de `.postman/resources.yaml`.

En pratique :
- **PR** : feedback rapide sur l’API GraphQL + chaque service de manière isolée.  
- **main** : pipeline complet (tests + coverage + sécurité + build Docker) pour garantir que l’ensemble de la plateforme est sain après merge.

## 📋 API publique et services

### API publique

- **GraphQL** :  
  - Endpoint : `POST /graphql` (voir `README_GRAPHQL.md` pour le détail des queries/mutations CRUD : users, profiles, matches, messages, media, subscriptions, actions).  
  - Playground : `GET /graphql`.  
- **Identity** : REST sur `:8080` (`/auth/signup`, `/auth/login`, `/auth/refresh`, `/auth/logout`, `/auth/sessions`, …).  
- **Postman** : voir `postman/README.md` pour l’environnement `VOW Local` et les collections `VOW GraphQL API` + `Identity`.

### Services applicatifs
| Service | Port | Description |
|---------|------|-------------|
| **Identity** | `8080` | Authentification et sessions |
| **User** | `8081` | Gestion utilisateurs de base |
| **Profile** | `8082` | Profils et préférences |
| **Matching** | `8083` | Algorithme de matching |
| **Interaction** | `8084` | Likes, passes, blocages |
| **Messaging API** | `8085` | API REST messagerie |
| **Messaging Gateway** | `8086` | WebSocket temps réel |
| **Media** | `8087` | Upload et gestion médias |
| **Notification** | `8088` | Emails, push, SMS |
| **Subscription** | `8089` | Abonnements et paiements |
| **Moderation** | `8090` | Modération et sécurité |
| **Analytics** | `8091` | Collecte et analyse données |

### Infrastructure
| Service | Port | Description |
|---------|------|-------------|
| **PostgreSQL** | `5432` | Base de données principale |
| **Redis** | `6379` | Cache et sessions |
| **MinIO** | `9000` | Stockage objet (console: `9001`) |
| **Prometheus** | `9090` | Métriques |
| **Grafana** | `3000` | Tableaux de bord |

## 🔧 Développement

### Structure du projet
```
vow-backend/
├── services/           # Microservices
│   ├── identity/       # Service d'authentification
│   ├── user/           # Service utilisateur
│   ├── profile/        # Gestion des profils
│   ├── matching/       # Algorithme de matching
│   ├── interaction/    # Interactions sociales
│   ├── messaging/      # Messagerie (api + gateway)
│   ├── media/          # Gestion des médias
│   ├── notification/   # Notifications
│   ├── subscription/   # Abonnements
│   ├── moderation/     # Modération
│   └── analytics/      # Analytics
├── crates/             # Bibliothèques partagées
│   └── common/         # Utilitaires communs
├── db/                 # Schéma et migrations
│   ├── migrations/     # Migrations SQL
│   └── create-data.sql # Données de test
├── observability/      # Configuration monitoring
├── scripts/            # Scripts utilitaires
├── docker-compose.yml  # Infrastructure locale
├── Cargo.toml          # Configuration workspace
└── Makefile            # Commandes de build
```

### Commandes Make utiles

```bash
make dev          # Démarrer toute l'infrastructure
make migrate      # Appliquer les migrations DB
make test         # Lancer tous les tests
make clean        # Nettoyer les builds
make docker-build # Builder toutes les images Docker
make docker-push  # Pousser les images vers le registry
```

### Variables d'environnement

Créer un fichier `.env` basé sur `.env.example` :

```bash
# Base de données
DATABASE_URL=postgresql://postgres:password@localhost:5432/vow

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_PRIVATE_KEY=your-private-key-here
JWT_ISSUER=vow-backend
JWT_AUDIENCE=vow-app

# Services externes
SMTP_HOST=smtp.gmail.com
STRIPE_SECRET_KEY=sk_test_...
```

## 🚢 Déploiement

### Environnements

- **Local** : Développement avec Docker Compose
- **Staging** : Déploiement Kubernetes sur cluster de test
- **Production** : Déploiement Kubernetes haute disponibilité

### CI/CD

Le projet utilise GitHub Actions pour :
- **Tests automatiques** sur chaque PR
- **Build des images Docker**
- **Déploiement automatique** sur staging/production
- **Vérifications de sécurité** avec Trivy

### Monitoring

- **Métriques** : Latence, throughput, taux d'erreur
- **Logs** : Centralisés avec Loki
- **Alertes** : Slack pour les incidents critiques
- **Tracing** : Jaeger pour le debugging

## 🤝 Contribution

### Processus de développement

1. **Fork** le repository
2. **Créer une branche** : `git checkout -b feature/nouvelle-fonctionnalite`
3. **Commiter** : `git commit -m 'Ajout nouvelle fonctionnalité'`
4. **Push** : `git push origin feature/nouvelle-fonctionnalite`
5. **Créer une PR** avec description détaillée

### Standards de code

- **Rust** : Suivre les [conventions Rust](https://rust-lang.github.io/api-guidelines/)
- **Commits** : Messages clairs et descriptifs
- **Tests** : Couverture minimum de 70%
- **Documentation** : README pour chaque service

### Code review

- Au moins **2 approbations** requises
- **Tests passent** sur CI
- **Linting** sans warnings
- **Documentation** à jour

## 📚 Documentation

- **[Architecture détaillée](docs/architecture.md)** - Vue d'ensemble technique
- **[API Documentation](docs/api.md)** - Spécifications des endpoints
- **[Déploiement](docs/deployment.md)** - Guides de déploiement
- **[Sécurité](docs/security.md)** - Politiques et bonnes pratiques

## 📄 Licence

Ce projet est sous licence **MIT**. Voir le fichier [LICENSE](LICENSE) pour plus de détails.

## 🙏 Remerciements

- **Rust Community** pour un écosystème incroyable
- **Open source contributors** pour les outils utilisés
- **Notre équipe** pour le travail acharné

---

**VOW** - *Connecting hearts, one match at a time* 💕