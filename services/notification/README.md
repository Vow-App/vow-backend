# Notification Service

Le service Notification gère l'envoi de notifications push, emails et SMS dans l'application VOW. Il assure la livraison fiable des messages importants et gère les préférences de notification des utilisateurs.

## Fonctionnalités

- **Notifications push** : Messages temps réel sur mobile
- **Emails transactionnels** : Inscription, sécurité, marketing
- **SMS** : Notifications critiques (matches, messages)
- **Templates** : Gestion des modèles de messages
- **Préférences** : Contrôle des notifications par utilisateur
- **Analytics** : Taux d'ouverture et d'engagement

## Variables d'environnement

| Variable | Description | Obligatoire |
|----------|-------------|-------------|
| `SERVICE_NAME` | Nom du service pour les logs | Oui |
| `HTTP_ADDR` | Adresse d'écoute HTTP (ex: `0.0.0.0:8086`) | Oui |
| `DATABASE_URL` | URL de connexion PostgreSQL | Oui |
| `REDIS_URL` | URL de connexion Redis | Oui |
| `SMTP_HOST` | Serveur SMTP | Oui* |
| `SMTP_PORT` | Port SMTP | Oui* |
| `SMTP_USERNAME` | Utilisateur SMTP | Oui* |
| `SMTP_PASSWORD` | Mot de passe SMTP | Oui* |
| `FCM_API_KEY` | Clé API Firebase Cloud Messaging | Oui* |
| `OTEL_EXPORTER_URL` | URL de l'exporter OpenTelemetry (optionnel) | Non |
| `RUST_LOG` | Niveau de logging (ex: `info,axum=debug`) | Non |

*Requis pour les fonctionnalités correspondantes

## Endpoints API (à implémenter)

### Envoi de notifications
- `POST /api/v1/notifications/push` - Envoi notification push
- `POST /api/v1/notifications/email` - Envoi d'email
- `POST /api/v1/notifications/sms` - Envoi de SMS

### Gestion des templates
- `POST /api/v1/templates` - Création d'un template
- `GET /api/v1/templates/{template_id}` - Récupération d'un template
- `PUT /api/v1/templates/{template_id}` - Mise à jour d'un template

### Préférences utilisateur
- `GET /api/v1/users/{user_id}/preferences` - Préférences de notification
- `PUT /api/v1/users/{user_id}/preferences` - Mise à jour des préférences

### Analytics
- `GET /api/v1/analytics/delivery-rates` - Taux de livraison
- `GET /api/v1/analytics/open-rates` - Taux d'ouverture

### Santé et monitoring
- `GET /healthz` - Vérification de santé du service
- `GET /readyz` - Vérification de readiness
- `GET /metrics` - Métriques Prometheus

## Types de notifications

### Temps réel
- **Nouveau match** : Notification immédiate
- **Nouveau message** : Alerte conversation
- **Super like** : Notification spéciale
- **Like mutuel** : Confirmation de match

### Transactionnelles
- **Inscription** : Bienvenue et vérification
- **Sécurité** : Changement de mot de passe
- **Paiement** : Confirmation d'abonnement

### Marketing
- **Recommendations** : Suggestions personnalisées
- **Rappels** : Réactivation d'utilisateurs inactifs
- **Promotions** : Offres spéciales

## Files d'attente

Le service utilise Redis pour la gestion des files :
- **High priority** : Notifications temps réel
- **Normal priority** : Emails transactionnels
- **Low priority** : Marketing et rappels

## Sécurité

- **Authentification** : Vérification des tokens JWT
- **Rate limiting** : Protection contre les abus
- **Validation** : Sanitisation des contenus
- **Logs** : Audit des envois

## Démarrage

```bash
# Depuis la racine du projet
cargo run -p notification
```

## Tests

```bash
# Tests unitaires
cargo test -p notification

# Tests d'intégration (nécessite services externes)
cargo test -p notification --features integration
```

## Déploiement

Le service est conteneurisé et peut être déployé via Docker :

```bash
docker build -f services/notification/Dockerfile -t vow/notification .
docker run -p 8086:8086 vow/notification
```

## Architecture

Le service Notification utilise :
- **Axum** pour le framework web
- **SQLx** pour l'accès à PostgreSQL
- **Redis** pour les files d'attente
- **Letture** pour les emails SMTP
- **FCM** pour les notifications push
- **Tokio** pour l'asynchrone
- **Tracing** pour les logs
- **OpenTelemetry** pour l'observabilité

## Performance

Le service est optimisé pour :
- **Délai faible** : Envoi rapide des notifications critiques
- **Débit élevé** : Gestion de milliers de notifications/minute
- **Fiabilité** : Retry automatique et circuit breakers
- **Monitoring** : Alertes sur les taux de livraison
