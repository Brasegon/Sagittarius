# Sagittarius

Logiciel de bord en Rust pour un prototype de rover martien.

Sagittarius reprend à petite échelle l'architecture d'un engin spatial : un ordinateur de bord, des équipements répartis sur un bus CAN, une station sol, des modes opérationnels et une gestion autonome des pannes (FDIR).

> **Statut : en développement.** La logique de décision (`flight-core`) et les formats d'échange (`protocol`) sont en cours de réalisation. Les autres composants décrits ici sont spécifiés, mais pas encore développés.

## Sommaire

- [Architecture](#architecture)
- [Composants](#composants)
- [Modes opérationnels](#modes-opérationnels)
- [Démarrage](#démarrage)
- [Utilisation](#utilisation)
- [Documentation](#documentation)
- [Feuille de route](#feuille-de-route)
- [Normes et protocoles](#normes-et-protocoles)

## Architecture

```mermaid
flowchart TB
    GS["Station sol"]
    OBC["Ordinateur de bord (obc-fw)"]
    BUS(["Bus CAN"])
    MOT["Carte moteurs (motor-fw)"]
    SEN["Carte capteurs (sensor-fw)"]
    GS <-->|"Télécommandes et télémétrie"| OBC
    OBC <--> BUS
    BUS <--> MOT
    BUS <--> SEN
```

La conception repose sur trois principes :

- **Décision séparée du matériel.** Les règles de vol sont regroupées dans une bibliothèque `no_std` sans accès aux périphériques. Le même code s'exécute sur PC, en simulation et sur la cible embarquée.
- **Repli en mode sûr.** Toute panne détectée conduit au mode `Safe`, moteurs coupés. Seule une commande du sol permet d'en sortir.
- **Sécurité locale.** Chaque carte protège son équipement sans dépendre de l'ordinateur de bord. La carte moteurs s'arrête d'elle-même si elle ne reçoit plus de consigne.

## Composants

| Crate | Cible | Rôle | Statut |
| --- | --- | --- | --- |
| [`flight-core`](flight-core) | `no_std` | Modes, détection des pannes, décisions | En cours |
| [`protocol`](protocol) | `no_std` | Encodage des paquets CCSDS/PUS et des trames CAN | En cours |
| `obc-app` | `no_std` | Tâches de l'ordinateur de bord, indépendantes du matériel | Planifié |
| `sim` | PC | Simulation des cartes et injection de pannes | Planifié |
| `obc-fw` | STM32 | Firmware de l'ordinateur de bord | Planifié |
| `motor-fw` | STM32 | Firmware de la carte moteurs | Planifié |
| `sensor-fw` | STM32 | Firmware de la carte capteurs | Planifié |

## Modes opérationnels

```mermaid
stateDiagram-v2
    [*] --> Boot
    Boot --> Idle: auto-test réussi
    Idle --> Teleop: commande du sol
    Idle --> Autonomous: commande du sol
    Teleop --> Idle: arrêt
    Autonomous --> Idle: arrêt
    Boot --> Safe: panne
    Idle --> Safe: panne
    Teleop --> Safe: panne ou liaison perdue
    Autonomous --> Safe: panne
    Safe --> Idle: reprise si aucune panne
```

| Mode | Description | Moteurs |
| --- | --- | --- |
| `Boot` | Démarrage et auto-test | Interdits |
| `Idle` | Attente d'une commande | Interdits |
| `Teleop` | Pilotage depuis le sol | Autorisés |
| `Autonomous` | Exécution autonome de la mission | Autorisés |
| `Safe` | Repli après une panne | Interdits |

La version actuelle gère le passage en `Safe` lorsque la batterie devient critique, c'est-à-dire après trois mesures consécutives sous le seuil. Les autres transitions sont planifiées.

## Démarrage

Prérequis : [Rust](https://rustup.rs) 1.85 ou version ultérieure.

```bash
git clone https://github.com/Brasegon/Sagittarius.git
cd Sagittarius
cargo test
```

Aucun matériel n'est nécessaire.

## Utilisation

`receive` enregistre chaque mesure reçue. `check` évalue les dernières valeurs connues et déclenche le passage en `Safe` si nécessaire.

```rust
use flight_core::state::{Measure, RoverFlightSystem, State};

let mut rover = RoverFlightSystem::init();
assert_eq!(rover.get_status(), State::Boot);

for _ in 0..3 {
    rover.receive(Measure::Battery { voltage_mv: 6000 });
}
rover.check();

assert_eq!(rover.get_status(), State::Safe);
```

## Documentation

| Document | Contenu |
| --- | --- |
| [Architecture logicielle](docs/architecture.md) | Responsabilités, dépendances entre crates, règles de conception, stratégie de test |
| [flight-core](docs/flight-core.md) | Interface, transitions, surveillance de la batterie, ajout d'une mesure |
| [Protocoles](docs/protocoles.md) | Spécification des échanges sol-bord et des messages CAN, état du développement, utilisation de `space_packet` |

La documentation de l'API se génère à partir du code :

```bash
cargo doc --open
```

## Feuille de route

1. **Logique de vol** : modes, commandes et gestion des pannes dans `flight-core`.
2. **Simulation** : exécution du logiciel de bord sur PC, avec cartes simulées et injection de pannes.
3. **Liaison sol** : télécommandes et télémétrie avec une station sol open source.
4. **Cible embarquée** : portage sur STM32, puis cartes moteurs et capteurs sur bus CAN.
5. **Autonomie** : suivi de points de passage et évitement d'obstacles.

## Normes et protocoles

| Domaine | Référence |
| --- | --- |
| Paquets sol-bord | [CCSDS](https://ccsds.org) Space Packet Protocol |
| Services de télécommande et de télémétrie | [ECSS-E-ST-70-41C](https://ecss.nl) (PUS) |
| Communication entre les cartes | Bus CAN |
