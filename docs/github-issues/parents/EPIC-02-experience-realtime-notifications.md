---
title: "[Epic] Expérience — Temps réel & Notifications (P1)"
labels: "epic,P1,backend"
---

## Objectif de l'Epic

Offrir une **expérience fluide** après le match : **chat en temps réel** (WebSocket) et **notifications** (nouveau match, nouveau message) pour que les utilisateurs n’aient pas à rafraîchir ou poller. Indispensable pour l’usage quotidien de l’app.

## Périmètre

| Sous-tâche | Issue | Description |
|------------|-------|-------------|
| - [ ] | #11 | **[P1] Messagerie temps réel (WebSocket)** : endpoint WebSocket authentifié (JWT), rooms par match_id, broadcast des nouveaux messages aux participants. |
| - [ ] | #12 | **[P1] Notifications (stockage + API + push)** : table user_notifications, émission après match/message, API liste + mark as read, base pour push FCM/APNs. |

## Critères de succès (Epic)

- Un utilisateur connecté en WebSocket reçoit en temps réel les messages envoyés dans un match dont il fait partie.
- Après un like mutuel, les deux utilisateurs ont une notification « nouveau match » ; après un message, le destinataire a une notification « nouveau message ». Les notifications sont listables et marquables comme lues.

## Référence

- Roadmap : `docs/VOW-BACKEND-ROADMAP-APPLICATION-RENCONTRE-100-OPERATIONNEL.md` — § 5.3, 5.4 ; Phase 2 (Expérience).
