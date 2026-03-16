---
title: "[P2] Paiements Stripe (webhook + checkout)"
labels: "priority:P2,epic:monetization,backend"
epic: "#21"
---

**Epic:** #21 [Epic] Monétisation & Abonnements (P2)

## Contexte

Les abonnements sont modélisés en base et exposés en lecture/suppression. Aucune intégration Stripe : pas de webhook pour activer/prolonger l’abonnement, pas de création de session de paiement.

## User story

**En tant qu’** utilisateur souhaitant souscrire à un abonnement,  
**je veux** être redirigé vers Stripe pour payer et voir mon abonnement activé automatiquement après paiement,  
**afin de** débloquer les fonctionnalités premium.

## Règles métier

- **Webhook Stripe** : sur événement « invoice.paid » ou « customer.subscription.updated », créer ou mettre à jour une ligne dans `vow.subscriptions` (user_id, tier, status, expires_at). Vérifier la **signature** du webhook pour la sécurité.
- **Idempotence** : utiliser l’id Stripe (subscription_id ou invoice_id) pour éviter de créer deux fois le même abonnement.
- **Checkout** : route ou mutation pour créer une « checkout session » Stripe et renvoyer l’URL (ou client_secret) au client pour redirection vers le paiement.

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Webhook** | Route POST `/webhooks/stripe` (ou dans un service dédié), vérification Stripe-Signature, parsing de l’événement, mise à jour de `vow.subscriptions` (et éventuellement `user_wallets`). |
| **Checkout** | Mutation ou REST : `createCheckoutSession(productId or priceId, successUrl, cancelUrl)` qui appelle l’API Stripe et retourne l’URL de la session. |
| **Documentation** | Configuration Stripe (clés, webhook secret), scénario de test avec Stripe CLI. |

## Livrables (checklist)

- [ ] Route webhook Stripe + vérification signature.
- [ ] Mise à jour de vow.subscriptions depuis le webhook (création ou mise à jour selon événement).
- [ ] Endpoint ou mutation createCheckoutSession (ou équivalent).
- [ ] Documentation et tests (mock Stripe ou Stripe CLI).

## Critères d’acceptation

- [ ] Un paiement réussi côté Stripe entraîne la création ou la mise à jour d’un abonnement actif en base pour l’utilisateur.
- [ ] Le client peut initier un checkout et être redirigé vers Stripe.

## Références

- Roadmap : § 5.6
- Dépendance : clés Stripe, webhook secret ; environnement de test Stripe recommandé.
