# Identity et Redis

Ce document décrit le rôle de **Redis** dans le service **Identity** (authentification VOW), la configuration et le dépannage.

## Rôle de Redis dans Identity

Le service Identity utilise Redis pour :

1. **Rate limiting**  
   Limitation du nombre de tentatives de login et de signup par IP (fenêtre glissante). Sans Redis, ces limites ne peuvent pas être appliquées correctement.

2. **Verrouillage après échec de login**  
   Après un login invalide, une clé temporaire est stockée en Redis (ex. 60 s) pour éviter le brute-force.

3. **Readiness**  
   L’endpoint `GET /readyz` vérifie que PostgreSQL **et** Redis sont joignables. Si Redis est injoignable, Identity renvoie 503 pour Login/Signup/Refresh.

Les **sessions** et **refresh tokens** sont gérés en base (PostgreSQL, schéma `identity`). Redis ne stocke pas les sessions ; il sert au rate limiting et à la détection d’abus.

## Configuration

| Variable    | Description                    | Exemple (local)              |
|------------|--------------------------------|------------------------------|
| `REDIS_URL` | URL de connexion Redis         | `redis://localhost:6379`      |
| En Docker  | Même service Redis du compose  | `redis://redis:6379`         |

- **En local** (cargo) : Redis doit être accessible sur la machine (ex. `redis://localhost:6379`).
- **Avec Docker Compose** : le service `identity` reçoit `REDIS_URL=redis://redis:6379` (nom du service `redis` dans le même réseau).

## Démarrer Redis en local

### Option 1 : Docker (conteneur seul)

```bash
docker run -d -p 6379:6379 --name redis redis:7
```

Puis lancer Identity : `cargo run -p identity` (avec `REDIS_URL=redis://localhost:6379` par défaut).

### Option 2 : Docker Compose (infra complète)

```bash
# Redis (et optionnellement Identity en conteneur). BDD via Supabase (DATABASE_URL dans .env).
docker compose up -d redis

# Puis soit Identity en local
cargo run -p identity

# Soit Identity en conteneur
docker compose up -d identity
```

Avec Compose, les services utilisent `redis://redis:6379` (réseau interne).

### Option 3 : Stack Identity uniquement (Redis + Identity)

Le fichier **`docker-compose.identity.yml`** lance uniquement Redis (nommé `identity-redis`) et le service Identity. Utile pour ne démarrer que l’auth sans le reste des services. La BDD est fournie via **Supabase** (`DATABASE_URL` dans `.env`).

```bash
# Définir DATABASE_URL dans .env, appliquer les migrations (make migrate), puis :
docker compose -f docker-compose.identity.yml up -d
```

- **identity-redis** : Redis dédié à cette stack (port 6379).
- **identity** : utilise `REDIS_URL=redis://identity-redis:6379` et `DATABASE_URL` (Supabase).

## Vérifier que Redis est utilisé

- **Readiness** : `GET http://localhost:8080/readyz` doit retourner **200** si DB et Redis sont OK.
- Si Redis est down : **503** avec corps `{"error": "redis_unavailable"}` sur Login/Signup/Refresh.

## Dépannage

| Symptôme | Cause probable | Action |
|----------|----------------|--------|
| **503** + `{"error": "redis_unavailable"}` | Redis injoignable ou `REDIS_URL` incorrect | Démarrer Redis, vérifier l’URL et le port (6379). |
| Readyz en échec | Redis ou DB injoignable | Vérifier `docker compose ps`, `REDIS_URL` et `DATABASE_URL`. |
| Connexion refusée sur 6379 | Redis non démarré | `docker run -d -p 6379:6379 redis:7` ou `docker compose up -d redis`. |

## Voir aussi

- **Service Identity** : [services/identity/README.md](../services/identity/README.md) (endpoints, variables, tests).
- **README principal** : section « Lancer les services » et « Alternative Docker ».
- **Variables d’environnement** : `.env.example` à la racine du repo.
