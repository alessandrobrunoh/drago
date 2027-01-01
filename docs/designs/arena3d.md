# Il gioco in 3D: prima parte, 20 contro 20

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-30

--------------------------------------------------------------------------------

## Overview

Il gioco passa al 3D. Three.js fa i modelli, che diventano file GLB; il client
Bevy li disegna. Le regole non cambiano: cambia solo come si vedono.

Conta prima di tutto la battaglia 20 contro 20, con quattro ruoli legati alle
rune. Poi tutto il resto del mondo: isola, città, territorio e dungeon.

## Goals

*   Una battaglia 20 contro 20 a 60 fotogrammi al secondo a 1920x1080 sul Mac M1.
*   Uno stile dipinto a mano, come miniature scolpite, con movimenti esagerati.
*   Da lontano si capisce chi è tank, DPS, healer o support, e di che squadra è.
*   Ogni runa fa una cosa diversa, non la stessa con numeri diversi.

## Non-Goals

*   Cambiare che cosa fanno le finestre: cambia solo il loro aspetto.
*   Un gioco nel browser: provato e scartato.

## Le quattro rune

| Runa | Ruolo | Verbo | Fa | Non fa mai |
|---|---|---|---|---|
| Fire | DPS | Consuma | Danni e bruciatura. Stordimenti e silenzi corti | Cure, scudi |
| Pietra | Tank | Blocca | Stordisce, silenzia, spinge, rallenta, indebolisce, si protegge | Cure |
| Holy | Healer | Ripara | Cura e purifica | Stordimenti, silenzi |
| Arcana | Support | Altera | Dà scudi e potenzia gli alleati, marchia i nemici e toglie i loro buff | Cure, stordimenti, silenzi |

Finché uno Scudo arcano regge, chi lo porta non si può stordire: è la risposta
del support agli ingaggi della Pietra.

Che cosa fa ogni spell con ogni runa, e con quali numeri, è in
[arsenal.md](arsenal.md).

### Quanto danno fa ogni runa

Rispetto alla stessa spell con Fire:

| | Senza runa | Fire | Pietra | Holy | Arcana |
|---|---|---|---|---|---|
| Q | 35-40% | 100% | 35-45% | 30-35% | 30-40% |
| W, E | 35-40% | 100% | 35-40% | 20-25% | 25-30% |

Contano i colpi su un bersaglio, senza la bruciatura. Alcune spell con Holy e
Arcana non fanno danni, perché fanno altro: con Holy la Sfera, il Cerchio, il Muro e
Fire Art curano soltanto, con Arcana il Muro protegge soltanto. Con Pietra il Muro
ferma i nemici e non li ferisce.

### Riferimento: Albion Online

Dalla raccolta pubblica `ao-data/ao-bin-dumps` del 26 novembre 2026. Interessano
le proporzioni, non i numeri: la vita e le distanze sono diverse dalle nostre.

| Ruolo | Spell | Danni o cure | Altro | Ricarica | Lancio |
|---|---|---|---|---|---|
| DPS | Meteor (E) | 434, raggio 5 | Spinge | 30 s | 2 s |
| DPS | Flame Pillar (E) | 200, raggio 4 | | 15 s | 0, fermo 0,25 s |
| DPS | Palla ad area (Q) | 70, raggio 3 | Fuoco a terra 4 s | 4 s | 0,5 s |
| Tank | Hammer E | 67, raggio 5,5 | Stordisce 2,25 s | 15 s | 0, fermo 0,8 s |
| Tank | Mace leap (E) | 203, raggio 5 | Stordisce 1,8 s nel raggio 3 | 25 s | 0 |
| Tank | Geyser (W) | 55, raggio 3 | Spinge | 10 s | 0, fermo 0,5 s |
| Healer | Holy Orb (W) | Cura 135 a 10 persone, raggio 7 | | 15 s | 0 |
| Healer | Holy Flash (Q) | Cura 106 a 10 persone, raggio 5 | Cala se ripetuta | 3,5 s | 0,4 s |
| Support | Arcane Orb (E) | 73, raggio 6 | Toglie i buff, silenzio 1,68 s | 20 s | 0, fermo 0,4 s |
| Support | Corridor (E) | | 8 s: alleati +60% velocità, nemici -30% | 44 s | 0 |
| Support | Shield (Q) | Scudo 300 per 2 s | Non si può spingere | 6 s | 0 |
| Support | Frazzle (W) | 125 | Difesa -30% per 4 s | 12 s | 0,5 s |

Che cosa se ne ricava:

*   Chi controlla o potenzia fa tra un sesto e metà dei danni di chi colpisce.
*   I colpi più forti si vedono arrivare. Da noi il Meteorite ha mezzo secondo di
    lancio e sette decimi di caduta.
*   Ogni persona colpita oltre la prima aggiunge l'8%. Da noi le spell delle armi
    non crescono con i bersagli, tranne la Freccia demoniaca: ×2 dal quarto.

## Composizione di una squadra di 20

5 tank, 4 healer, 3 support, 8 DPS (4 da vicino, 4 da lontano), divisi in quattro
gruppi da cinque. Tutti hanno il tier 3, lo stesso elmo, la stessa armatura con la
Bolla protettiva e le stesse scarpe: cambiano arma, runa e spell scelte. Sono scritti in
`crates/clash/src/roster.rs`.

| Ruolo e runa | Quanti | Arma: Q, W, E | Elmo | Scarpe |
|---|---:|---|---|---|
| Tank che ingaggia, Pietra | 1 | Spada: Colpo netto, Fendente dall'alto, Taglio del silenzio | Scudo vitale | Corsa |
| Tank che ingaggia, Pietra | 1 | Bastone: Cerchio, Fire Art, Meteorite | Scudo vitale | Corsa |
| Tank che difende, Pietra | 2 | Bastone: Sfera, Muro, Meteorite | Scudo vitale | Capriola |
| Tank che difende, Pietra | 1 | Spada: Giro di lama, Fendente dall'alto, Taglio del silenzio | Purificazione | Capriola |
| DPS da vicino, Fire | 4 | Spada: ognuno una coppia diversa di Q e W, Taglio del silenzio | Scudo vitale | 2 Capriola, 2 Corsa |
| DPS da lontano, Fire | 2 | Arco: Freccia perforante, Frecce esplosive, Freccia demoniaca | Concentrazione | Capriola |
| DPS da lontano, Fire | 1 | Bastone: Cerchio, Fire Art, Meteorite | Concentrazione | Capriola |
| DPS da lontano, Fire | 1 | Arco: Freccia multipla, Freccia dal cielo, Freccia demoniaca | Concentrazione | Capriola |
| Healer, Holy | 1 | Bastone: Sfera, Muro, Meteorite | Purificazione | Capriola |
| Healer, Holy | 1 | Bastone: Cerchio, Fire Art, Meteorite | Concentrazione | Capriola |
| Healer, Holy | 1 | Arco: Freccia multipla, Freccia dal cielo, Freccia demoniaca | Purificazione | Capriola |
| Healer, Holy | 1 | Bastone: Sfera, Fire Art, Meteorite | Concentrazione | Capriola |
| Support, Arcana | 1 | Bastone: Cerchio, Fire Art, Meteorite | Purificazione | Capriola |
| Support, Arcana | 1 | Arco: Freccia perforante, Freccia dal cielo, Freccia demoniaca | Purificazione | Capriola |
| Support, Arcana | 1 | Spada: Colpo netto, Danza della lama, Taglio del silenzio | Purificazione | Corsa |

## Il simulatore

`crates/clash` fa combattere due squadre uguali con le stesse regole del gioco. Le due
parti si alternano negli ingaggi, circa uno ogni 30 secondi. `examples/clash` le mostra,
oppure fa solo i conti:

```sh
cargo run --features dev --example clash -- 20                  # guarda
cargo run --features dev --example clash -- 20 --numbers 20     # venti battaglie, solo conti
```

`--numbers` dice:

*   chi vince e quanto dura in media una battaglia;
*   danni, cure, scudi e morti di ogni ruolo;
*   per ogni ingaggio, chi è stato preso, chi è caduto entro 4 secondi e chi è stato
    abbattuto in un colpo solo;
*   quante volte si usano Bolla, Scudo vitale, Purificazione e Capriola.

Serve a controllare i numeri di [arsenal.md](arsenal.md). Le altre opzioni sono nel
[README](../../README.md#grandi-scontri-da-guardare).

## Technical Plan

```mermaid
flowchart LR
    T["tools/models: Three.js"] --> A["assets/models e assets/ground"]
    A --> S["crates/client/src/render/scene"]
    R["crates/rules + crates/content"] --> S
    R --> C["crates/clash: battaglia e bot"]
    C --> E["examples/clash: scontri da guardare"]
    S --> E
```

| Cartella | Contenuto |
|---|---|
| `tools/models` | Forme, colori, scheletro e movimenti, scritti nel codice. Ne escono i GLB |
| `render/scene/ground.rs` | Terreno, e le aree delle spell dipinte sopra |
| `render/scene/people.rs` | Personaggi: la runa sceglie il corpo, l'arma i movimenti |
| `render/scene/props.rs` | Tutto ciò che sta fermo: alberi, muri, edifici |
| `crates/clash` | Campo, armate, capitani e bot. Dipende solo da `drago-rules` |

*   **Visuale:** come Albion Online e League of Legends. La telecamera è in
    prospettiva, a 54 gradi dal terreno e con un angolo di 30, e la rotella la
    avvicina davvero. Chi è in fondo appare un quinto più piccolo.
*   **Due camere:** sopra quella 3D ce n'è una piatta, con nomi, barre e numeri. Le
    regole del mondo piatto non cambiano: solo la `Lens` (`render/scene/lens.rs`) sa
    dove la scena mostra un punto del terreno, e quale terreno c'è sotto il mouse.
*   **Assi:** una casella è un metro. Il punto `(x, y)` delle regole sta in
    `(x, altezza, y)`.
*   **Squadre:** lo stesso modello, con un altro colore sulle parti di squadra.

### Aspetto

Proporzioni normali, un po' eroiche. Il ruolo si legge dalla sagoma, la
runa dal colore di arma ed effetti, la squadra dai vestiti, dall'anello a terra e
dalla barra della vita.

| Runa | Sagoma | Colore |
|---|---|---|
| Pietra | Largo, armatura pesante, elmo con le corna e mantello | `#D19C60` |
| Fire | Snello, cappuccio e sciarpa | `#FF7926` |
| Holy | Alto, veste chiara e aureola | `#FFDA38` |
| Arcana | Cappello a punta, veste e cristalli | `#A56BFF` |

Azzurri `#3A7ED6`, Rossi `#CE3A2E`.

Mappa e personaggi sono miniature scolpite e dipinte a mano. Il riferimento per
colori e atmosfera è [`reference.png`](reference.png); per le forme lo sono
[`reference-hero.png`](reference-hero.png) e [`reference-tree.png`](reference-tree.png).

*   **Sculture, non giocattoli:** ogni modello è scolpito con `tools/models/sculpt.js`.
    Pieghe, cinghie, corteccia e bordi rovinati sono nella forma, non disegnati sopra.
*   **Prima la sagoma:** poche forme grandi, poi quelle medie, poi pochi dettagli. Dalla
    camera del gioco si deve riconoscere subito chi è e da che parte sta.
*   **Alleggeriti alla fine:** una scultura ha centomila triangoli; `src/sculpted.ts` toglie
    quelli che dal gioco non si vedono e la lega allo scheletro.
*   **Luce dipinta:** calda dove batte il sole, viola in ombra, arancione da dietro, con un
    bordo irregolare come lo lascia il pennello. Sta in `assets/shaders/painted.wesl` e
    vale per tutta la scena. `tools/models/look.js` la ripete per le pagine di prova.
*   **Colori:** personaggi, armi e punti di interesse sono accesi. Il terreno e ciò
    che sta fermo sono più calmi, perché si vedano prima i personaggi e le spell.
*   **Movimenti esagerati:** carica lenta, colpo velocissimo, corpo che si schiaccia
    e arma che si allunga nel colpo.

Il colore di un vertice dice anche che cosa è, con il suo alfa: stoffa, pelle, pietra,
metallo, legno, colore della squadra o luce propria (`KIND` in `toy.ts`). Così il
modello di una squadra e dell'altra è lo stesso file.

### Interfaccia

Il riferimento è `docs/designs/reference.png`: metallo scuro e consumato, bordi di
bronzo smussati, angoli tagliati, luce dall'alto a sinistra.

*   **Finestre:** ferro scuro con una cornice di bronzo, titoli d'oro, parole chiare. Ciò
    che si clicca sporge, ciò che contiene qualcosa è incavato; il bordo dice ancora la
    qualità di un oggetto, l'oro ciò che è scelto.
*   **Barre:** a punta alle due estremità, con la luce in alto e il numero in mezzo: verde
    la vita, rossa quella dei nemici, blu il mana, arancio la spell che parte.
*   **Spell:** caselle quadrate nel bronzo, con il tasto su una piccola targa. Ciò che non è
    una spell è tondo. La ricarica si chiude come un orologio.
*   **Ritratti:** fotografie dei modelli in un anello di bronzo. Il gioco non ha livelli,
    quindi non c'è la targa del livello.
*   **Sulla testa:** nome chiaro con l'ombra, barra scura e sottile a punta: verde per me,
    blu per gli alleati, rossa per i nemici.
*   **Mappe:** in una cornice di bronzo, con i colori del mondo: erba d'oliva d'autunno,
    sentieri ocra, rocce tra il viola e il bruno.
*   **Temi:** Cuoio ha fondi bruni e bronzo, Ferro fondi grigi e acciaio. Cambia solo
    l'immagine del metallo e il fondo: posti e misure sono gli stessi.
*   **Icone:** quelle di prima, ridisegnate lisce da `tools/atlas/src/smooth.rs`.
*   **Caratteri:** Asap per titoli, nomi e danni, Asap Condensed per il resto.

### Prestazioni

| Voce | Limite |
|---|---|
| Un fotogramma, con 40 personaggi e tutti gli effetti | 16 ms |
| Triangoli di un eroe, con la sua arma | 6.000 |
| Triangoli di chi abita la città | 10.000 |
| Triangoli di un albero o di una casa | 6.000 e 9.000 |
| Immagini di un modello | Nessuna |
| Pixel della scena 3D | 1,6 milioni, poi ingrandita |
| Ombre | Una sola luce, mappa 2048 |

In uno scontro gli eroi sono 40, alti un dito: nel gioco ce n'è una copia leggera, che da
lì non si distingue da quella intera di 12.000 triangoli. Quella intera serve ai ritratti
e all'immagine iniziale.

## Comandi

Quelli di oggi: clic destro cammina, clic sinistro attacca, `Q W E` arma, `R D F`
elmo, armatura e scarpe, `S` ferma, `Spazio` attacca il nemico più vicino al mouse.
La rotella avvicina la camera.
