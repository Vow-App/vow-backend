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
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8080`) | Oui |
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
- `POST /auth/login` - Connexion utilisateur
- `POST /auth/refresh` - Rafraîchissement du token d'accès
- `POST /auth/logout` - Déconnexion (invalidation du refresh token)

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
