# Subscription Service

Le service Subscription gère les abonnements premium, les paiements et la monétisation dans l'application VOW. Il intègre avec des passerelles de paiement et gère les différents niveaux d'abonnement.

## Fonctionnalités

- **Gestion des abonnements** : Création, mise à jour, annulation
- **Paiements** : Intégration Stripe/PayPal
- **Facturation** : Génération automatique des factures
- **Webhooks** : Traitement des événements de paiement
- **Analytics** : Revenus et métriques d'abonnement
- **Remises et coupons** : Système de promotion

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8087`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `STRIPE_SECRET_KEY` | Clé secrète Stripe | Oui* |
| `STRIPE_WEBHOOK_SECRET` | Secret webhook Stripe | Oui* |
| `PAYPAL_CLIENT_ID` | Client ID PayPal | Non |
| `PAYPAL_CLIENT_SECRET` | Client Secret PayPal | Non |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

*Requis pour l'intégration Stripe

## Endpoints API (à implémenter)

### Abonnements
- `POST /api/v1/subscriptions` - Création d'abonnement
- `GET /api/v1/subscriptions/{user_id}` - Statut d'abonnement
- `PUT /api/v1/subscriptions/{subscription_id}` - Mise à jour
- `DELETE /api/v1/subscriptions/{subscription_id}` - Annulation

### Paiements
- `POST /api/v1/payments/create-session` - Session de paiement Stripe
- `POST /api/v1/payments/webhook` - Webhook de paiement
- `GET /api/v1/payments/{payment_id}` - Statut d'un paiement

### Produits
- `GET /api/v1/products` - Liste des produits disponibles
- `POST /api/v1/products` - Création d'un produit (admin)
- `PUT /api/v1/products/{product_id}` - Mise à jour produit

### Analytics
- `GET /api/v1/analytics/revenue` - Revenus par période
- `GET /api/v1/analytics/churn` - Taux de désabonnement
- `GET /api/v1/analytics/conversion` - Taux de conversion

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Niveaux d'abonnement

### Gratuit
- Matching basique
- Likes limités
- Profils limités

### Premium
- Likes illimités
- Voir qui vous a liké
- Super likes
- Boosts de profil

### Premium Plus
- Filtres avancés
- Mode incognito
- Réactivation automatique
- Support prioritaire

## Intégration paiement

### Stripe
- **Checkout Sessions** : Sessions de paiement sécurisées
- **Subscriptions** : Abonnements récurrents
- **Webhooks** : Gestion des événements de paiement
- **Refunds** : Remboursements automatiques

### PayPal (optionnel)
- **Express Checkout** : Paiement rapide
- **Subscriptions** : Abonnements récurrents
- **IPN** : Notifications de paiement

## Sécurité

- **Chiffrement** : Données de paiement sensibles chiffrées
- **Validation** : Vérification des webhooks
- **Audit** : Logs complets des transactions
- **Compliance** : Respect PCI DSS

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p subscription
```

## Tests

```bash
# Tests unitaires
cargo test -p subscription

# Tests d'intégration (nécessite Stripe test keys)
cargo test -p subscription --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/subscription/Dockerfile -t vow/subscription .
docker run -p 8087:8087 vow/subscription
```

## Base de données

Le service utilise PostgreSQL avec les tables suivantes :
- `subscriptions` - Abonnements actifs
- `payments` - Historique des paiements
- `products` - Produits disponibles
- `user_wallets` - Crédits utilisateur

## Architecture

Le service Subscription utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour le cache des sessions
- **Stripe SDK** pour l'intégration paiement
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Transactions sécurisées** : Chiffrement end-to-end
- **Disponibilité** : Architecture résiliente
- **Scalabilité** : Gestion de milliers de transactions/minute
- **Monitoring** : Alertes sur les échecs de paiement
