---
title: "[P2] Quotas (daily_quotas appliqués aux likes)"
labels: "priority:P2,epic:monetization,backend"
epic: "#21"
---

**Epic:** #21 [Epic] Monétisation & Abonnements (P2)

## Contexte

Les tables `vow.daily_quotas` et `vow.user_wallets` existent et le repo expose des getters. La logique métier (limite de likes/super_likes par jour) n’est pas branchée : les actions like/super_like ne consomment pas de quota et ne sont pas refusées quand le quota est dépassé.

## User story

**En tant qu’** utilisateur (ou produit),  
**je veux** qu’un nombre limité de likes (et super_likes) soit autorisé par jour selon mon abonnement,  
**afin de** gérer l’engagement et la monétisation (quota gratuit vs premium).

## Règles métier

- Lors de la création d’une action **like** ou **super_like**, consommer un quota (daily_quotas) selon la configuration (user, tier, date).
- Si le quota est **dépassé** : refuser avec **QuotaExceeded** + message clair.
- Optionnel : query **myDailyQuota** (ou équivalent) pour afficher le nombre de likes/super_likes restants à l’utilisateur.

## Spécification technique

- **Service** : dans `ActionService::create_action`, avant ou après validation, vérifier le quota (daily_quotas) pour like/super_like ; si dépassé, retourner `AppError::QuotaExceeded`.
- **Repo** : utiliser ou étendre le repo existant pour daily_quotas (lecture du quota du jour, incrément ou comptage des actions du jour).
- **GraphQL** : l’erreur QuotaExceeded est déjà dans `AppError` ; optionnellement exposer une query `myDailyQuota` (reste likes, super_likes pour la journée).

## Livrables (checklist)

- [ ] Vérification quota dans ActionService pour like et super_like.
- [ ] Retour d’erreur QuotaExceeded avec message clair lorsque le quota est dépassé.
- [ ] (Optionnel) Query myDailyQuota pour afficher le reste à l’utilisateur.
- [ ] Tests (quota non dépassé → succès ; quota dépassé → QuotaExceeded).

## Critères d’acceptation

- [ ] Au-delà du quota journalier configuré, une tentative de like (ou super_like) renvoie une erreur QuotaExceeded compréhensible par le client.
- [ ] (Optionnel) Le client peut afficher le nombre de likes restants via l’API.

## Références

- Roadmap : § 5.7
- Tables : `vow.daily_quotas`, `vow.user_wallets` ; `api/src/error.rs` (QuotaExceeded).
