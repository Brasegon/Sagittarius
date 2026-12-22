# flight-core

`flight-core` est la bibliothèque de décision du rover. Elle reçoit des mesures déjà décodées, détecte les pannes et détermine le mode opérationnel. Elle est `no_std` et n'accède à aucun périphérique.

## Interface

| Élément | Rôle |
| --- | --- |
| `state::State` | Mode opérationnel du rover |
| `state::Measure` | Mesure transmise à la bibliothèque |
| `state::RoverFlightSystem` | État complet du système de vol |
| `battery::Battery` | Suivi de la tension et détection de batterie critique |

`RoverFlightSystem` s'utilise en trois temps :

1. `init()` crée le système en mode `Boot`.
2. `receive(measure)` enregistre une mesure, sans prendre de décision.
3. `check()` évalue les dernières valeurs et passe en `Safe` si l'une d'elles est critique.

`check` est à appeler après chaque mesure pour réagir rapidement, et à intervalle régulier pour détecter, à terme, les équipements qui n'émettent plus. L'appeler plusieurs fois de suite est sans effet supplémentaire.

Le mode se lit avec `get_status()`. Il ne peut pas être modifié depuis l'extérieur de la bibliothèque.

## Transitions

| Mode actuel | Déclencheur | Nouveau mode | Statut |
| --- | --- | --- | --- |
| Tous | Batterie critique | `Safe` | En place |
| `Boot` | Auto-test réussi | `Idle` | Planifié |
| `Idle` | Commande de téléopération | `Teleop` | Planifié |
| `Idle` | Commande d'autonomie | `Autonomous` | Planifié |
| `Teleop`, `Autonomous` | Commande d'arrêt | `Idle` | Planifié |
| `Teleop` | Liaison perdue | `Safe` | Planifié |
| Tous | Auto-test échoué, équipement muet ou en panne | `Safe` | Planifié |
| `Safe` | Commande de reprise, sans panne active | `Idle` | Planifié |

Deux règles s'appliquent dans tous les cas :

- Le retour à la normale d'une mesure ne fait pas sortir de `Safe`.
- La perte de liaison n'interrompt pas le mode `Autonomous`, qui ne dépend pas du sol.

## Surveillance de la batterie

| Paramètre | Constante | Valeur |
| --- | --- | --- |
| Seuil critique | `BATTERY_CRITICAL_MV` | 6600 mV |
| Mesures basses consécutives | `MAX_CHECK_BATTERY_CRITICAL` | 3 |

- Une mesure inférieure ou égale au seuil incrémente un compteur. Une mesure supérieure le remet à zéro.
- La batterie est critique lorsque le compteur atteint la limite. Ce filtrage évite de réagir à une chute de tension brève, par exemple au démarrage des moteurs.
- Sans aucune mesure, la batterie n'est pas considérée comme critique.

Le seuil est provisoire. Il suppose une batterie LiPo à deux cellules et devra être ajusté selon le modèle retenu.

## Ajouter une mesure

1. Créer un module dédié à l'équipement, sur le modèle de `battery`, avec une méthode qui enregistre la mesure et une méthode qui indique si l'état est critique.
2. Ajouter une variante à `Measure`, avec l'unité dans le nom du champ.
3. Ajouter l'équipement à `RoverFlightSystem`, puis compléter `receive` et `check`.
4. Couvrir par des tests l'absence de mesure, la valeur au seuil et le retour à la normale.

## Tests

Les tests unitaires de chaque module se trouvent dans `src/<module>/tests.rs` :

```bash
cargo test -p flight-core
```

## Points ouverts

- Comportement d'une commande d'arrêt reçue alors que le rover est déjà à l'arrêt.
- Condition d'effacement d'un auto-test échoué.
- Reprise après un moteur bloqué, dont l'état n'est plus observable une fois les moteurs coupés.
- Durée au-delà de laquelle une mesure est considérée comme périmée.
