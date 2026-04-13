# VOW Backend 🏆

> **VOW** - *Where Connections Begin*

Un backend moderne et scalable pour une application de rencontre, construit avec Rust et une architecture de microservices. VOW offre une expérience de matching intelligente avec des fonctionnalités premium, de la modération avancée et des analytics complets.

## 🌟 Fonctionnalités principales

### 🤝 Matching intelligent
- **Match automatique** : lorsqu’ils se likent mutuellement (like ou super like), un match est créé automatiquement et les deux utilisateurs accèdent à la conversation sans action supplémentaire
- **Algorithme de compatibilité** avancé basé sur les préférences et le comportement
- **Suggestions personnalisées** en temps réel
- **Super likes** et **boosts** pour augmenter la visibilité
- **Filtres premium** pour les utilisateurs abonnés

### 💬 Messagerie temps réel
- **Chat instantané** avec WebSocket (`GET /ws`) — détails et format des messages : [docs/websocket-chat.md](docs/websocket-chat.md)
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
   docker-compose up -d redis minio prometheus grafana
   ```
   La BDD est gérée via **Supabase** : définir `DATABASE_URL` dans `.env` (URL de connexion Supabase). Aucun conteneur Postgres dans le compose.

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
   - Redis doit être démarré pour Identity (ex. `docker run -d -p 6379:6379 redis:alpine`). Voir [docs/IDENTITY_REDIS.md](docs/IDENTITY_REDIS.md) pour le rôle de Redis, la config et le dépannage. **Stack Identity seule** : `docker compose -f docker-compose.identity.yml up -d` (Redis `identity-redis` + Identity ; `DATABASE_URL` requis dans `.env`).
   - Autres services (optionnels) : `cargo run -p user`, `cargo run -p profile`, etc.
   - **Alternative Docker** : définir `DATABASE_URL` dans `.env`, puis `make migrate` et `docker compose up -d redis` (et optionnellement minio, prometheus, grafana). Lancer l’API et Identity en conteneurs : `docker compose up -d identity api`. L’API GraphQL est alors sur `http://localhost:3000/graphql`. (Grafana passe sur le port 3001.)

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

### Modèle de branches (main / dev / feature-fix)

- **main** : production-ready ; déploiement ou release. Ne reçoit que des PR depuis `dev`.
- **dev** : branche d'intégration. Les branches `feature/*` et `fix/*` sont mergées ici via PR.
- **feature/xxx**, **fix/xxx** : branches éphémères (ex. `feature/match-algo`, `fix/login-redirect`), supprimées après merge.

Le workflow principal (`ci.yml`) tourne sur **push** et **pull_request** vers `dev` et `main`. Les jobs lourds (Docker build, scan d'images) ne tournent que lorsque la cible est **main**.

### Pipeline principal — `.github/workflows/ci.yml`

Déclenché sur **push** et **pull_request** vers les branches **dev** et **main** (avec `paths-ignore` pour `*.md`, `postman/**`, `.postman/**`).

- **lint_test** (toujours) :
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `cargo nextest run --workspace` (ou `cargo test --workspace`)
  - `cargo llvm-cov … --fail-under-lines 70` (couverture minimale 70 %).
- **trivy** (toujours) : scan vulnérabilités FS (OS + libs), échec si CRITICAL/HIGH.
- **gitleaks** (toujours) : détection de secrets dans le repo.
- **docker_build** et **trivy-image** : **uniquement quand la cible est main** (PR vers main ou push sur main). Build de tous les services + scan des images `vow/api:ci` et `vow/identity:ci`.

### Branch protection (recommandé, à configurer dans GitHub → Settings → Branches)

- **dev** : exiger une PR avant merge ; status checks requis : `lint_test` (et optionnellement `trivy`, `gitleaks`). Optionnel : exiger que la branche soit à jour.
- **main** : exiger une PR avant merge ; status checks requis : `lint_test`, `trivy`, `gitleaks`, `docker_build`, `trivy-image`. Idéalement : ne merger que des PR depuis `dev`.

### CI GraphQL — `.github/workflows/ci-graphql.yml`

Déclenché manuellement (`workflow_dispatch`) :

- `graphql-check` : fmt, clippy, tests workspace.
- `service-tests` : matrice par package affecté (api, identity, user, …).
- `trivy-api`, `gitleaks-pr`, `lint_openapi`, `lint_postman_resources`.

## 📋 API publique et services

### API publique

- **GraphQL** :  
  - Endpoint : `POST /graphql` (voir `README_GRAPHQL.md` pour le détail des queries/mutations CRUD : users, profiles, matches, messages, media, subscriptions, actions).  
  - Sandbox : `GET /graphql` redirige vers [Apollo Studio Sandbox](https://studio.apollographql.com/sandbox/explorer) (endpoint local pré-rempli).  
  - Schéma SDL (pour le codegen frontend) : `GET /graphql/schema.graphql`.  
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
├── .cursor/
│   └── rules/          # Règles Cursor (contexte projet, ingénierie)
│       └── *.mdc        # Fichiers de règles appliqués par l’IDE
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
# Base de données (Supabase recommandé)
DATABASE_URL=postgresql://postgres.[ref]:[pwd]@aws-0-[region].pooler.supabase.com:6543/postgres?sslmode=require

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
2. **Créer une branche** : `git checkout -b feature/nouvelle-fonctionnalite` (ou `fix/xxx` pour un correctif).
3. **Commiter** : `git commit -m 'Ajout nouvelle fonctionnalité'`
4. **Push** : `git push origin feature/nouvelle-fonctionnalite`
5. **Ouvrir une PR vers `dev`** (ou vers `main` si release depuis `dev`) avec description détaillée.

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
- **Règles Cursor (`.cursor/rules/*.mdc`)** - Contexte technique et fonctionnel du projet, règles d’ingénierie et conventions ; chargées automatiquement par Cursor pour guider l’assistant (voir [vow-backend-project.mdc](.cursor/rules/vow-backend-project.mdc))

## 📄 Licence

Ce projet est sous licence **MIT**. Voir le fichier [LICENSE](LICENSE) pour plus de détails.

## 🙏 Remerciements

- **Rust Community** pour un écosystème incroyable
- **Open source contributors** pour les outils utilisés
- **Notre équipe** pour le travail acharné

---

**VOW** - *Connecting hearts, one match at a time* 💕