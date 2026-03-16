---
title: "[P1] Notifications (stockage + API + push)"
labels: "priority:P1,epic:notifications,backend"
epic: "#19"
---

**Epic:** #19 [Epic] Expérience — Temps réel & Notifications (P1)

## Contexte

Le service `services/notification` existe mais se limite à une route « hello ». Pas de modèle de notifications (nouveau like, nouveau match, nouveau message), ni d’API de lecture ou d’envoi push.

## User story

**En tant qu’** utilisateur,  
**je veux** voir une liste de notifications (nouveau match, nouveau message, etc.) et les marquer comme lues,  
**afin de** rester engagé et ne pas manquer d’interactions.

## Règles métier

- **Types** : nouveau_match, nouveau_message, like_received (optionnel selon produit).
- **Émission** : après création de match (like mutuel), après envoi de message (pour l’autre participant).
- **Stockage** : table `user_notifications` (id, user_id, type, payload jsonb, read_at, created_at) avec index (user_id, read_at, created_at).
- **API** : liste paginée pour l’utilisateur connecté, mutation « mark as read » (une ou toutes).
- **Push mobile** : stocker les tokens FCM/APNs par utilisateur ; après création d’une notification, appeler un service d’envoi (FCM/APNs) pour notifier l’app mobile (documentation et premier pas suffisant en P1).

## Spécification technique

| Élément | Détail |
|--------|--------|
| **Migration** | Création de `vow.user_notifications` (id uuid, user_id uuid, notification_type enum ou text, payload jsonb, read_at timestamptz, created_at timestamptz). Index user_id, (user_id, read_at, created_at). Optionnel : `push_tokens` (user_id, token, platform, created_at). |
| **Repo** | notification_repo : create, list_by_user avec pagination, mark_as_read, mark_all_as_read. |
| **Service** | NotificationService (create, list, mark_read). Appelé depuis MatchService (après create_match) et MessageService (après send_message). |
| **GraphQL** | Query `myNotifications(limit, after)`, mutations `markNotificationRead(id)`, `markAllNotificationsRead`. |
| **Push** | Endpoint pour enregistrer/supprimer un token ; après create notification, job ou appel synchrone vers FCM/APNs (doc + premier pas en P1). |

## Livrables (checklist)

- [ ] Migration user_notifications (et optionnellement push_tokens).
- [ ] Repo + service de notifications.
- [ ] Branchement dans match_service et message_service.
- [ ] Queries/mutations GraphQL (et/ou REST).
- [ ] Documentation et, si possible, enregistrement de token + un appel FCM/APNs de test.

## Critères d’acceptation

- [ ] Après un like mutuel, les deux utilisateurs ont une entrée « nouveau match » dans leur liste de notifications.
- [ ] Après un message, le destinataire a une entrée « nouveau message ».
- [ ] Les notifications sont listables (paginées) et marquables comme lues (une ou toutes).

## Références

- Roadmap : § 5.4
- Dépendance optionnelle : FCM/APNs ; le stockage et l’API in-app peuvent être livrés sans push.
