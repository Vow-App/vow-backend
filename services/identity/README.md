# Identity Service

Le service Identity gère l'authentification et l'autorisation des utilisateurs dans l'application VOW. Il fournit des fonctionnalités de connexion, d'inscription, de gestion des sessions et de validation des tokens JWT.

## Fonctionnalités

- **Inscription utilisateur** : Création de nouveaux comptes avec validation des données
- **Authentification** : Connexion avec email/mot de passe
- **Gestion des sessions** : Création et suppression de sessions utilisateur
- **Tokens JWT** : Génération et validation de tokens d'accès et de rafraîchissement
- **JWKS** : Exposition des clés publiques pour validation des tokens
- **Monitoring** : Endpoints de santé et métriques

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Non (défaut: identity) |
| `IDENTITY_HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8080`). Préféré à `HTTP_ADDR` pour éviter le conflit avec l'API (3000). | Non (défaut: 0.0.0.0:8080) |
| `HTTP_ADDR` | Utilisé si `IDENTITY_HTTP_ADDR` n'est pas défini | Non |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `JWT_PRIVATE_KEY` | Clé privée pour signer les JWT | Oui |
| `JWT_ISSUER` | Émetteur des tokens JWT | Oui |
| `JWT_AUDIENCE` | Audience des tokens JWT | Oui |
| `ARGON2_SECRET_SALT` | Sel secret pour le hashage des mots de passe | Oui |
| `REFRESH_TOKEN_PEPPER` | Pepper pour les tokens de rafraîchissement | Oui |

## Endpoints API

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness (base de données, Redis)
- `GET /metrics` - Métriques Prometheus

### Authentification
- `POST /auth/signup` - Inscription d'un nouvel utilisateur
- `POST /auth/login` - Connexion utilisateur (valide contre **vow.authentication**)
- `POST /auth/refresh` - Rafraîchissement du token d'accès
- `POST /auth/logout` - Déconnexion (invalidation du refresh token)

### Lien avec la BDD
- **Credentials** : une seule table, **vow.authentication** (`user_id`, `login`, `password_hash`).
- **Login** : lit `vow.authentication`, vérifie le mot de passe et émet JWT/sessions.
- **Signup** : crée `vow.users` puis **vow.authentication** (même `login` / `password_hash`).
- Pour que la vérification fonctionne, `password_hash` doit être un hash **Argon2** avec le même `ARGON2_SECRET_SALT` que dans le .env. Les comptes créés via Signup sont déjà dans ce format.
- **Seed (insert-data.sql)** : le script `db/insert-data.sql` crée des lignes dans `vow.authentication` avec un hash **MD5** de `local-part(email) || 'vow_salt_2024'`. Au premier login réussi avec ces comptes, Identity accepte encore le MD5, puis **re-hash** automatiquement le mot de passe en Argon2 et met à jour `vow.authentication`. Pour ces users seedés, le mot de passe par défaut recommandé est la partie avant `@` (ex. `user42` pour `user42@gmail.com`).

### Gestion des sessions
- `GET /auth/sessions` - Liste des sessions actives de l'utilisateur
- `DELETE /auth/sessions/{id}` - Suppression d'une session spécifique

### Clés publiques
- `GET /.well-known/jwks.json` - Clés publiques JWKS pour validation des tokens

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p identity
```

**Prérequis** : PostgreSQL (voir `DATABASE_URL`) et **Redis** doivent être accessibles. Sans Redis, Login/Signup/Refresh renvoient **503** avec `{"error": "redis_unavailable"}`.

Documentation dédiée **Identity + Redis** (rôle, configuration, Docker, dépannage) : [docs/IDENTITY_REDIS.md](../../docs/IDENTITY_REDIS.md).

```bash
# Exemple : lancer Redis en local (Docker)
docker run -d -p 6379:6379 redis:alpine
```

## Dépannage

| Réponse Postman | Cause | Action |
|-----------------|--------|--------|
| **503** + `{"error": "redis_unavailable"}` | Redis injoignable | Démarrer Redis (`REDIS_URL`, par défaut `redis://localhost:6379`). |
| **503** + `{"error": "database_unavailable"}` | PostgreSQL injoignable | Vérifier `DATABASE_URL`, réseau, et que la base est démarrée. |
| Connexion refusée | Le service Identity ne tourne pas | `cargo run -p identity` depuis la racine (écoute sur le port 8080). |

Tester la readiness : `GET {{identity_url}}/readyz` (retourne 200 si DB et Redis sont OK).

## Tests

```bash
# Tests unitaires
cargo test -p identity

# Tests d'intégration (nécessite une base de données)
cargo test -p identity --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/identity/Dockerfile -t vow/identity .
docker run -p 8080:8080 vow/identity
```

## Architecture

Le service Identity utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le stockage des sessions
- **JWT** pour l'authentification stateless
- **Argon2** pour le hashage des mots de passe
- **OpenTelemetry** pour l'observabilité
