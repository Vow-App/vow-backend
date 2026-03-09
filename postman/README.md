# Postman – VOW Backend

Une **collection par service** pour tester les APIs VOW (Rust/Axum). Un seul **environnement** fournit les URLs de chaque service.

## Fichiers

| Fichier / Dossier | Description |
|-------------------|-------------|
| `VOW-Local.postman_environment.json` | Environnement local : `api_url`, `identity_url`, `user_url`, … (ports par défaut ci‑dessous), `auth_token`, `refresh_token`, `session_id`. |
| `collections/` | Une collection Postman par service. |

### Collections (une par service)

| Collection | Fichier | Port par défaut | Contenu |
|------------|---------|-----------------|---------|
| **VOW API** | `vow-api.postman_collection.json` | 3000 | GET `/`, `/health` ; GET `/users/:id`, `/users/:id/profile`, `/users/:id/matches`, `/users/:id/media` ; GET `/matches/:id`, `/media/:id` |
| **Identity** | `identity.postman_collection.json` | 8080 | Auth (signup, login, refresh, logout, sessions), JWKS, healthz/readyz/metrics |
| **User** | `user.postman_collection.json` | 8081 | GET `/api/v1/`, healthz, readyz, metrics |
| **Profile** | `profile.postman_collection.json` | 8082 | Idem |
| **Matching** | `matching.postman_collection.json` | 8083 | Idem |
| **Interaction** | `interaction.postman_collection.json` | 8084 | Idem |
| **Media** | `media.postman_collection.json` | 8085 | Idem |
| **Notification** | `notification.postman_collection.json` | 8086 | Idem |
| **Subscription** | `subscription.postman_collection.json` | 8087 | Idem |
| **Moderation** | `moderation.postman_collection.json` | 8088 | Idem |
| **Analytics** | `analytics.postman_collection.json` | 8089 | Idem |
| **Messaging Gateway** | `messaging-gateway.postman_collection.json` | 8090 | Idem |
| **Messaging API** | `messaging-api.postman_collection.json` | 8091 | Idem (éviter conflit avec Media en local) |

## Import dans Postman

1. Ouvrir Postman.
2. **Environnement** : *Import* → `postman/VOW-Local.postman_environment.json`.
3. **Collections** : *Import* → glisser-déposer les fichiers de `postman/collections/` dont tu as besoin (ou tout le dossier).
4. Sélectionner l’environnement **VOW Local** (en haut à droite).

## Utilisation

- Démarrer le(s) service(s) concerné(s), par ex. `cargo run -p api` (API, port 3000), ou le binaire du service Identity (port 8080), etc.
- Chaque collection utilise sa variable d’URL (`api_url`, `identity_url`, …). Tu peux modifier les valeurs dans l’environnement si tes services écoutent sur d’autres ports ou hostnames.
- **VOW API** : pour **Get User By ID**, **Get Profile By User ID**, etc., renseigner `user_id`, `match_id`, `media_id` dans l’environnement avec des UUID réels (ex. IDs depuis ta base `vow.users`, `vow.matches`, `vow.media`). Des placeholders sont fournis par défaut.
- **Identity** : après **Login**, copier `access_token` dans `auth_token` et `refresh_token` dans `refresh_token` pour les requêtes protégées (Logout, List sessions, Revoke session).
- Pour **Revoke session**, renseigner `session_id` (ex. un ID renvoyé par List sessions).

## SSL (HTTPS avec certificat personnalisé)

Si tu appelles une API en **HTTPS** (ex. Supabase), Postman : *Settings* → *Certificates* → *Add Certificate* avec le domaine et le fichier CA (ex. `config/supabase-root-2021.crt`). Pour `http://localhost`, aucun certificat n’est nécessaire.
