# Architecture logicielle

Ce document décrit le découpage du logiciel, les responsabilités de chaque composant et les règles de conception communes. Seuls `flight-core` et `protocol` sont en cours de développement. Les autres composants sont décrits tels qu'ils sont spécifiés.

## Principe général

Toute information suit le même chemin, quel que soit l'équipement concerné :

1. **Mesurer.** Une carte publie une mesure ou un état sur le bus.
2. **Décider.** L'ordinateur de bord transmet cette information à `flight-core`, qui détermine le mode du rover.
3. **Agir.** L'ordinateur de bord applique la décision : consignes, arrêt d'urgence, compte rendu au sol.

## Responsabilités

| Composant | Fait | Ne fait pas |
| --- | --- | --- |
| `flight-core` | Détermine le mode, détecte les pannes, valide les commandes | Lire un périphérique, attendre un délai, envoyer un message |
| `protocol` | Convertit les messages en octets et inversement | Prendre une décision |
| `obc-app` | Enchaîne les tâches de bord et appelle `flight-core` | Accéder directement au matériel |
| `obc-fw` | Relie `obc-app` aux périphériques du STM32 | Contenir des règles de vol |
| `motor-fw` | Asservit les moteurs et les coupe en cas de problème local | Décider du mode du rover |
| `sensor-fw` | Lit, convertit, filtre et publie les mesures | Interpréter les mesures |
| `sim` | Exécute `obc-app` sur PC, simule les cartes, injecte des pannes | Réécrire la logique de bord |

## Dépendances entre crates

```mermaid
flowchart LR
    OBCFW["obc-fw"] --> APP["obc-app"]
    SIM["sim"] --> APP
    SIM --> PROTO["protocol"]
    APP --> CORE["flight-core"]
    APP --> PROTO
    MOT["motor-fw"] --> PROTO
    SEN["sensor-fw"] --> PROTO
```

`flight-core` ne dépend d'aucun autre crate. `obc-app` accède au lien sol, au bus CAN et à l'horloge par des traits, implémentés par `obc-fw` sur la cible et par `sim` sur PC.

## Règles de conception

- **Pas d'allocation dynamique à bord.** Les bibliothèques embarquées sont `no_std` et n'utilisent que des structures de taille fixe.
- **Le temps vient de l'extérieur.** `flight-core` ne possède pas d'horloge. L'heure lui sera fournie par l'appelant, ce qui rend les délais testables sans attente réelle.
- **Unités explicites.** Les grandeurs physiques sont des entiers dont le nom porte l'unité, par exemple `voltage_mv`.
- **Absence de mesure distincte de zéro.** Une valeur jamais reçue est représentée par `None`.
- **Un seul point d'entrée par flux.** Le décodage des octets reçus est concentré dans `protocol`.

## Exemple : panne d'un moteur

```mermaid
sequenceDiagram
    participant M as motor-fw
    participant A as obc-app
    participant F as flight-core
    participant G as Station sol
    Note over M: Roue bloquée, moteurs coupés
    M->>A: État des moteurs
    A->>F: Mesure
    Note over F: Décision, passage en Safe
    F-->>A: Mode Safe
    A->>M: Arrêt d'urgence
    A->>G: Événement
```

La carte moteurs coupe les moteurs dès la détection, sans attendre l'ordinateur de bord. La décision de `flight-core` porte sur la suite de la mission : rester en `Safe` jusqu'à une commande de reprise.

## Stratégie de test

| Niveau | Contenu | Statut |
| --- | --- | --- |
| Tests unitaires | `flight-core` et `protocol`, sur PC | En place |
| Simulation logicielle (SIL) | Logiciel de bord complet sur PC, bus CAN virtuel | Planifié |
| Matériel dans la boucle (HIL) | Firmware sur STM32, cartes simulées par le PC | Planifié |
| Injection de pannes | Carte muette, mesure aberrante, liaison coupée, roue bloquée | Planifié |
