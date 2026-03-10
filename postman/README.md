# Postman – VOW Backend

Un dossier **Postman complet** pour tester l’API VOW (Rust/Axum, GraphQL) :  
- une collection métier **VOW GraphQL API** pour tout le CRUD,  
- une collection **Identity** pour l’auth,  
- et des collections techniques par service (healthz/readyz/metrics).

## Fichiers

| Fichier / Dossier | Description |
|-------------------|-------------|
| `VOW-Local.postman_environment.json` | Environnement local : `api_url`, `identity_url`, `user_url`, … (ports ci‑dessous), `auth_token`, `refresh_token`, `session_id`, `user_id`, `match_id`, `media_id`. |
| `collections/VOW GraphQL API/` | Collection principale GraphQL (toutes les queries/mutations CRUD). |
| `collections/Identity/` | Auth (signup, login, refresh, logout, sessions), JWKS, healthz/readyz/metrics. |
| `collections/*` | Collections techniques par service (`User`, `Profile`, `Matching`, etc.) avec `healthz`, `readyz`, `metrics`, `/api/v1/`. |

### Ports par défaut (environnement `VOW Local`)

| Variable | Port | Service |
|----------|------|---------|
| `api_url` | 3000 | API GraphQL principale |
| `identity_url` | 8080 | Service Identity |
| `user_url` | 8081 | Service User |
| `profile_url` | 8082 | Service Profile |
| `matching_url` | 8083 | Service Matching |
| `interaction_url` | 8084 | Service Interaction |
| `media_url` | 8085 | Service Media |
| `notification_url` | 8086 | Service Notification |
| `subscription_url` | 8087 | Service Subscription |
| `moderation_url` | 8088 | Service Moderation |
| `analytics_url` | 8089 | Service Analytics |
| `messaging_gateway_url` | 8090 | Messaging Gateway |
| `messaging_api_url` | 8091 | Messaging API |

## Import dans Postman

1. Ouvrir Postman.
2. **Environnement** : *Import* → `postman/VOW-Local.postman_environment.json` puis sélectionner **VOW Local**.
3. **Collections** : *Import* → glisser‑déposer :
   - le dossier `postman/collections/VOW GraphQL API/` (obligatoire),  
   - le dossier `postman/collections/Identity/` (recommandé),  
   - optionnellement les autres dossiers de `postman/collections/` pour les health checks des micro‑services.

## Utilisation

- Démarrer l’API principale : `cargo run -p api` (port 3000), et les services dont tu as besoin (Identity, etc.).
- **VOW GraphQL API** :
  - `API Info`, `Health Check` pour vérifier que l’API répond.  
  - Requêtes GraphQL CRUD :
    - **User** : `updateMyEmail`, `updateMyPhoneNumber`, `updateMyLocation`, `clearMyEmail`, `clearMyPhoneNumber`, `clearMyLocation`, `me`, `user(id)`.  
    - **Profile** : `upsertProfile`, `deleteProfile`.  
    - **Matches** : `createMatch`, `matchesForUser`, `match(id)`, `deleteMatch`.  
    - **Messages** : `sendMessage`, `editMessage`, `addReaction`, `messagesForMatch`, `message(id)`, `deleteMessage`.  
    - **Media** : `addMedia`, `mediaForUser`, `media(id)`, `deleteMedia`.  
    - **Subscriptions** : `subscription(id)`, `activeSubscriptionForUser`, `deleteSubscription`.  
    - **Actions / Support** : `createAction`, `action(id)`, `deleteAction`, `topPicksForUser`.  
  - Toutes ces requêtes utilisent `{{api_url}}/graphql` et, pour les mutations protégées, le header `Authorization: Bearer {{auth_token}}`.
- **Identity** (valide les identifiants contre **vow.authentication** en BDD) :
  - Utiliser `Signup` puis `Login` pour obtenir un `access_token` et `refresh_token`.  
  - Copier `access_token` dans `auth_token` et `refresh_token` dans `refresh_token` dans l’environnement pour les requêtes protégées.  
  - `List sessions` / `Revoke session` utilisent `session_id` (un ID de session réel).

## SSL (HTTPS avec certificat personnalisé)

Si tu appelles une API en **HTTPS** (ex. Supabase), Postman : *Settings* → *Certificates* → *Add Certificate* avec le domaine et le fichier CA (ex. `config/supabase-root-2021.crt`).  
Pour les appels locaux (`http://localhost`), aucun certificat n’est nécessaire.
