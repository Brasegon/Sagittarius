# Protocoles de communication

Ce document spécifie les échanges entre le sol et le bord, puis entre les cartes. Leur réalisation est regroupée dans le crate `protocol`.

**Il s'agit d'une spécification de travail.** État du développement :

| Format | Statut |
| --- | --- |
| En-tête primaire CCSDS | Développé, module `space_packet` |
| Paquet complet, en-tête et données | Développé, module `packet` |
| Commandes, format provisoire en attendant PUS | Ping développé, module `command` |
| En-tête secondaire PUS, heure et CRC-16 | Planifié |
| Données propres à chaque service PUS | Contenu à définir |
| Messages CAN | Planifié |
| Encodage COBS pour le lien série | Planifié |

Deux protocoles distincts sont utilisés, sans imbrication de l'un dans l'autre :

| Liaison | Protocole | Usage |
| --- | --- | --- |
| Sol et ordinateur de bord | CCSDS Space Packet et services PUS | Télécommandes et télémétrie |
| Ordinateur de bord et cartes | Bus CAN | Consignes, mesures, états |

## Liaison sol-bord

Chaque télécommande ou télémétrie est un Space Packet. Son format cible est le suivant :

| Champ | Taille | Contenu |
| --- | --- | --- |
| En-tête primaire CCSDS | 6 octets | Type, identifiant d'application, compteur de séquence, longueur |
| En-tête secondaire PUS | 5 octets en télécommande, 13 octets en télémétrie | Service et sous-service |
| Données | Variable | Selon le service |
| CRC-16 | 2 octets | Détection des paquets corrompus |

L'en-tête secondaire PUS et le CRC-16 seront ajoutés dans un second temps. Ils font partie du champ de données du Space Packet : leur ajout ne modifie pas le format de l'en-tête primaire.

Sur un lien série, chaque paquet est encodé en COBS et terminé par un octet nul, ce qui permet de se resynchroniser après la perte d'un octet. En TCP, utilisé en simulation, le champ longueur suffit à séparer les paquets.

### En-tête primaire

| Champ | Taille | Valeur |
| --- | --- | --- |
| Version | 3 bits | Toujours 0 |
| Type | 1 bit | 0 pour la télémétrie, 1 pour une télécommande |
| En-tête secondaire | 1 bit | 1 si un en-tête PUS est présent, 0 sinon |
| APID | 11 bits | Identifiant d'application. `0x000` et `0x7FF` sont réservés par les normes |
| Drapeaux de séquence | 2 bits | Toujours `11`, paquet complet |
| Compteur de séquence | 14 bits | Numéro du paquet |
| Longueur | 16 bits | Nombre d'octets qui suivent l'en-tête, moins un |

Le module `space_packet` réalise ce format :

| Élément | Rôle |
| --- | --- |
| `Header` | Champs de l'en-tête |
| `Header::encode` | Produit les 6 octets, ou une erreur `EncodeError` si une valeur ne tient pas dans son champ |
| `Header::decode` | Relit les 6 octets, ou renvoie une erreur `DecodeError` si la version n'est pas 0 ou si le paquet est découpé en segments |
| `HEADER_LEN` | Taille de l'en-tête |
| `MAX_APID`, `MAX_SEQUENCE_COUNT`, `MAX_DATA_LEN` | Valeurs maximales des champs |

```rust
use protocol::space_packet::{Header, PacketType};

let header = Header {
    packet_type: PacketType::Telecommand,
    has_secondary_header: false,
    apid: 0x001,
    sequence_count: 1,
    data_len: 5,
};

let bytes = header.encode().unwrap();
assert_eq!(bytes, [0x10, 0x01, 0xC0, 0x01, 0x00, 0x04]);
assert_eq!(Header::decode(&bytes), Ok(header));
```

- `data_len` est le nombre réel d'octets de données. Le « moins un » demandé par la norme est appliqué par `encode` et `decode`.
- Les deux APID réservés ne sont pas refusés : il revient à l'appelant de ne pas les utiliser.
- Le rover utilise un seul APID, `0x001`, pour les télécommandes comme pour la télémétrie.

### Paquet complet

Le module `packet` assemble l'en-tête primaire et les données, sans interpréter ces dernières :

| Élément | Rôle |
| --- | --- |
| `Packet::new` | Crée un paquet sans en-tête secondaire et déduit `data_len` des données |
| `Packet::encode` | Écrit le paquet dans un tampon fourni par l'appelant et renvoie sa taille |
| `Packet::decode` | Relit un paquet, ou renvoie une erreur si l'en-tête est refusé ou si la taille reçue diffère de celle annoncée |

```rust
use protocol::packet::Packet;
use protocol::space_packet::PacketType;

let packet = Packet::new(PacketType::Telecommand, 0x001, 1, &[0x01]);

let mut buffer = [0; 64];
let len = packet.encode(&mut buffer).unwrap();
assert_eq!(buffer[..len], [0x10, 0x01, 0xC0, 0x01, 0x00, 0x00, 0x01]);
assert_eq!(Packet::decode(&buffer[..len]), Ok(packet));
```

Les données relues ne sont pas copiées : le paquet reste lié au tampon de réception.

### Commandes

Tant que l'en-tête secondaire PUS n'est pas en place, le premier octet des données d'une télécommande est le numéro de la commande. Ses paramètres éventuels suivent, octet de poids fort en premier.

| Numéro | Commande | Paramètres | Taille totale |
| --- | --- | --- | --- |
| `0x01` | Ping, test de liaison | Aucun | 1 octet |

Le module `command` réalise ce format :

| Élément | Rôle |
| --- | --- |
| `Command` | Commandes connues et leurs paramètres |
| `Command::encode` | Écrit la commande dans un tampon fourni par l'appelant et renvoie sa taille |
| `Command::decode` | Relit une commande, ou renvoie une erreur si son numéro est inconnu ou si sa taille est incorrecte |

Envoi d'un ping par le sol, puis lecture par le rover :

```rust
use protocol::command::Command;
use protocol::packet::Packet;
use protocol::space_packet::PacketType;

let mut data = [0; 16];
let data_len = Command::Ping.encode(&mut data).unwrap();
let packet = Packet::new(PacketType::Telecommand, 0x001, 1, &data[..data_len]);

let mut buffer = [0; 64];
let len = packet.encode(&mut buffer).unwrap();
assert_eq!(buffer[..len], [0x10, 0x01, 0xC0, 0x01, 0x00, 0x00, 0x01]);

let received = Packet::decode(&buffer[..len]).unwrap();
assert_eq!(Command::decode(received.data), Ok(Command::Ping));
```

Le module décrit uniquement le format des commandes. Leur exécution, dont la réponse au ping, relève de l'ordinateur de bord et n'est pas encore développée.

### En-tête secondaire

Le format suit l'ECSS-E-ST-70-41C, clause 7.4.

Télécommande :

| Champ | Taille | Valeur |
| --- | --- | --- |
| Version de PUS | 4 bits | Toujours 2 |
| Comptes rendus demandés | 4 bits | Acceptation, début, avancement, fin |
| Service | 8 bits | Voir le tableau des services |
| Sous-service | 8 bits | Action demandée |
| Source | 16 bits | Émetteur de la commande |

Télémétrie :

| Champ | Taille | Valeur |
| --- | --- | --- |
| Version de PUS | 4 bits | Toujours 2 |
| État de l'horloge | 4 bits | Toujours 0, non géré |
| Service | 8 bits | Voir le tableau des services |
| Sous-service | 8 bits | Type de compte rendu |
| Compteur de messages | 16 bits | Par type et par destinataire, 0 s'il n'est pas tenu |
| Destination | 16 bits | Destinataire du compte rendu |
| Heure | 48 bits | Heure du compte rendu, au format CUC |

### Heure

L'heure suit le format CUC de la norme CCSDS 301.0-B-4 : un temps écoulé depuis le 1er janvier 1970 à 0 h UTC, comme l'heure Unix.

| Champ | Taille | Valeur |
| --- | --- | --- |
| Secondes | 32 bits | Secondes entières |
| Fraction | 16 bits | Reste, en 1/65 536 de seconde |

- La taille étant fixe, le préambule qui décrit le format (*P-field*) n'est pas transmis.
- Dans Yamcs, ce format correspond aux options `epoch: UNIX` et `implicitPField: 0x2E`.

### CRC-16

Le calcul suit l'ECSS-E-ST-70-41C, annexe B.1 : polynôme `0x1021`, valeur initiale `0xFFFF`.

- Il porte sur tout le paquet, en-tête primaire compris.
- Le résultat est placé à la fin du paquet, octet de poids fort en premier.
- À la réception, le calcul sur le paquet complet, CRC compris, doit donner 0. Sinon, le paquet est corrompu.

### Services PUS

| Service | Usage |
| --- | --- |
| 1 | Vérification des télécommandes : acceptation, exécution, refus motivé |
| 3 | Télémétrie périodique |
| 5 | Événements : changement de mode, panne détectée |
| 8 | Commandes de mode et de conduite |
| 17 | Test de liaison |

## Bus CAN

### Règles

- Un identifiant désigne un type de message et n'a qu'un seul émetteur.
- Plus l'identifiant est petit, plus le message est prioritaire.
- Les entiers sont encodés en gros-boutiste (*big-endian*).
- Une trame contient au maximum 8 octets de données.

### Messages

| Identifiant | Message | Émetteur | Données |
| --- | --- | --- | --- |
| `0x010` | Arrêt d'urgence | Ordinateur de bord | Aucune |
| `0x100` | Consigne de vitesse | Ordinateur de bord | Gauche puis droite, en mm/s, entiers signés de 16 bits |
| `0x110` | État des moteurs | Carte moteurs | 7 octets, voir ci-dessous |
| `0x200` | Mesures de la centrale inertielle | Carte capteurs | À définir |
| `0x210` | Distance à l'obstacle | Carte capteurs | À définir |
| `0x700` + numéro de nœud | Signal de vie (*heartbeat*) | Chaque carte | Aucune |

La consigne de vitesse est émise à période fixe, même inchangée. La carte moteurs coupe les moteurs si elle n'en reçoit plus.

### État des moteurs

Ce message est publié à période fixe, et immédiatement lorsqu'une panne apparaît.

| Octets | Contenu |
| --- | --- |
| 0 et 1 | Vitesse gauche mesurée, en mm/s, entier signé |
| 2 et 3 | Vitesse droite mesurée, en mm/s, entier signé |
| 4 | État du moteur gauche |
| 5 | État du moteur droit |
| 6 | État de la carte |

| Code | État d'un moteur | État de la carte |
| --- | --- | --- |
| 0 | Normal | Active |
| 1 | Ne tourne pas malgré la consigne | Coupée, faute de consigne |
| 2 | Défaut signalé par le driver | Coupée par arrêt d'urgence |
| 3 | Réservé | Coupée à la suite d'une panne |

La carte transmet ce qu'elle constate, non la cause : sans mesure de courant, une roue bloquée et un encodeur défaillant ne se distinguent pas.

## Points ouverts

- Format de la télémétrie, dont la réponse au ping, tant que PUS n'est pas en place.
- Périodes d'émission de la consigne de vitesse, de l'état des moteurs et des signaux de vie.
- Délai de coupure de la carte moteurs en l'absence de consigne.
- Choix entre le service PUS 8 et un service privé pour les commandes de mode et de conduite.
- Message transportant la tension de la batterie, et carte chargée de la mesurer.
- Contenu et unités des mesures inertielles et de la distance à l'obstacle.
- Numéro de nœud attribué à chaque carte.
