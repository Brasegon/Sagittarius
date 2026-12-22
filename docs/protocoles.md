# Protocoles de communication

Ce document spécifie les échanges entre le sol et le bord, puis entre les cartes. **Il s'agit d'une spécification de travail : rien n'est encore développé.** Ces formats seront réalisés dans le crate `protocol`.

Deux protocoles distincts sont utilisés, sans imbrication de l'un dans l'autre :

| Liaison | Protocole | Usage |
| --- | --- | --- |
| Sol et ordinateur de bord | CCSDS Space Packet et services PUS | Télécommandes et télémétrie |
| Ordinateur de bord et cartes | Bus CAN | Consignes, mesures, états |

## Liaison sol-bord

Chaque télécommande ou télémétrie est un Space Packet :

| Champ | Taille | Contenu |
| --- | --- | --- |
| En-tête primaire CCSDS | 6 octets | Type, identifiant d'application, compteur de séquence, longueur |
| En-tête secondaire PUS | Variable | Service et sous-service |
| Données | Variable | Selon le service |
| CRC-16 | 2 octets | Détection des paquets corrompus |

Sur un lien série, chaque paquet est encodé en COBS et terminé par un octet nul, ce qui permet de se resynchroniser après la perte d'un octet. En TCP, utilisé en simulation, le champ longueur suffit à séparer les paquets.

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

| Identifiant | Message | Émetteur |
| --- | --- | --- |
| `0x010` | Arrêt d'urgence | Ordinateur de bord |
| `0x100` | Consigne de vitesse, gauche et droite, en mm/s | Ordinateur de bord |
| `0x110` | État des moteurs | Carte moteurs |
| `0x200` | Mesures de la centrale inertielle | Carte capteurs |
| `0x210` | Distance à l'obstacle | Carte capteurs |
| `0x700` + numéro de nœud | Signal de vie (*heartbeat*) | Chaque carte |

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

- Périodes d'émission de la consigne de vitesse, de l'état des moteurs et des signaux de vie.
- Délai de coupure de la carte moteurs en l'absence de consigne.
- Choix entre le service PUS 8 et un service privé pour les commandes de mode et de conduite.
- Message transportant la tension de la batterie, et carte chargée de la mesurer.
