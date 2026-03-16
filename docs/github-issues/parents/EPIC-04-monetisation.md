---
title: "[Epic] Monétisation & Abonnements (P2)"
labels: "epic,P2,backend"
---

## Objectif de l'Epic

Activer la **monétisation** : **paiements Stripe** (checkout + webhook pour activer/prolonger l’abonnement) et **quotas** (limite de likes/super_likes par jour selon le tier) pour différencier usage gratuit et premium.

## Périmètre

| Sous-tâche | Issue | Description |
|------------|-------|-------------|
| - [ ] | #14 | **[P2] Paiements Stripe (webhook + checkout)** : route webhook Stripe (signature, idempotence), mise à jour vow.subscriptions ; endpoint/mutation createCheckoutSession pour redirection client. |
| - [ ] | #17 | **[P2] Quotas (daily_quotas appliqués aux likes)** : consommation du quota like/super_like dans ActionService, erreur QuotaExceeded si dépassement ; optionnel myDailyQuota. |

## Critères de succès (Epic)

- Un paiement réussi côté Stripe entraîne la création ou la mise à jour d’un abonnement actif en base ; le client peut initier un checkout et être redirigé vers Stripe.
- Au-delà du quota journalier configuré, une tentative de like (ou super_like) renvoie une erreur QuotaExceeded compréhensible par le client.

## Référence

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` — § 5.6, 5.7 (quotas) ; Phase 3.
