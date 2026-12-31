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
*   Uno stile da cartone animato, come BAPBAP e Albion Online, anche nei movimenti.
*   Da lontano si capisce chi è tank, DPS, healer o support, e di che squadra è.
*   Ogni runa fa una cosa diversa, non la stessa con numeri diversi.

## Non-Goals

*   Cambiare che cosa fanno le finestre: cambia solo il loro aspetto.
*   Un gioco nel browser: provato e scartato.

## Le quattro rune

| Runa | Ruolo | Verbo | Fa | Non fa mai |
|---|---|---|---|---|
| Fire | DPS | Consuma | Danni e bruciatura, di più su chi già brucia | Controllo, cure, scudi |
| Pietra | Tank | Blocca | Stordisce, spinge, tira, si protegge | Cure |
| Holy | Healer | Ripara | Cura e purifica | Controllo |
| Arcana | Support | Altera | Potenzia e protegge gli alleati, marchia, silenzia e toglie i buff ai nemici | Cure, stordimenti |

Eccezione: una spell che stordisce o tira per sua natura (Morsa, Mareggiata) lo
fa con Fire, Pietra e Holy, come oggi. Santuario è uguale con tutte le rune.

### Quanto danno fa ogni runa

Rispetto alla stessa spell con Fire:

| | Fire | Pietra | Holy | Arcana |
|---|---|---|---|---|
| Q | 100% | circa 60% | circa 45% | circa 50% |
| W, E | 100% | 35-50% | 20-35% | 25-40% |

La Q di Holy e Arcana resta abbastanza forte da poter giocare da soli.

Contano i colpi su un bersaglio, senza la bruciatura e la scia a terra. Per la
Trappola conta anche la Torcia, che è metà dei suoi danni. Una W o una E può non
fare danni, se fa altro: per esempio il Cerchio e la Barriera.

### Arcana, spell per spell

Stati nuovi, in `crates/content/src/statuses/runic/`:

| Stato | Effetto |
|---|---|
| `ArcaneMark`, Marchio arcano | Debuff, 4 s: danni subiti +8%. Uno solo per bersaglio |
| `ArcaneSurge`, Flusso | Buff, 4 s: danni e cure fatti +10% |
| `ArcaneCurrent`, Corrente | Buff, 1,2 s: velocità +35%, velocità d'attacco +25% |
| `ArcaneDrag`, Risacca | Debuff, 1,2 s: velocità -30% |
| `RunicArcaneFury`, Furore arcano | Buff, 6 s: velocità +20%, rigenerazione del mana +100% |
| `RunicArcaneExplosive`, Frecce arcane | Buff, 6 s: le frecce esplodono, 10 danni, e lasciano il Marchio |
| `RunicHaloArcane`, Alone arcano | Buff, 1,5 s: mana +60%, danni e cure fatti +5% |

| Spell | Con Arcana |
|---|---|
| Taglio | 35 danni, Marchio 3 s |
| Affondo | 60 danni, Marchio, 6 mana agli alleati colpiti |
| Freccia | 25 danni, Marchio 3 s |
| Tiro in corsa | 55 danni, Marchio |
| Sfera | 30 danni, scudo 20 per 3 s agli alleati colpiti |
| Scintilla | Su un nemico 28 danni e Marchio 3 s, su un alleato Flusso 3 s |
| Fianco | 40 danni, agli alleati attraversati In scia 2 s |
| Furore | Furore arcano |
| Onda | 55 danni, toglie i buff |
| Fendente dall'alto | 70 danni, silenzio 1,5 s |
| Salto indietro | 40 danni, silenzio 0,8 s |
| Ventaglio | 40 danni, Indebolito runico 3 s |
| Frecce esplosive | Frecce arcane |
| Trappola | 45 danni, silenzio 1,5 s, Marchio |
| Balzo | 35 danni, scudo 60 per 3 s agli alleati vicini all'arrivo |
| Cerchio | Per 5 s Flusso a chi è dentro, 4 mana al secondo |
| Barriera | Gli alleati che la passano hanno scudo 60 e Flusso. I nemici perdono i buff |
| Alone | Alone arcano |
| Santuario | Come con le altre rune |
| Danza | 45 danni a scatto, Flusso agli alleati attraversati, al terzo silenzio 1 s |
| Mareggiata | Tira, 70 danni, silenzio 1,2 s |
| Freccia del drago | 90 danni, toglie i buff, Marchio 5 s |
| Frecce dal cielo | 16 danni a colpo, Marchio finché si resta dentro |
| **Morsa: Orbe arcano** | Niente stordimento: toglie i buff, dopo 0,3 s 85 danni e silenzio 1,7 s |
| **Cataclisma: Corridoio arcano** | 80 danni, poi per 6 s una striscia: Corrente agli alleati, Risacca ai nemici |

Le ultime due sono prese da Albion Online. I valori sono di partenza: li decide
la prova di equilibrio.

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
*   I colpi più forti si vedono arrivare (2 s di lancio). Il controllo parte quasi
    subito ma chi lo lancia resta fermo.
*   Ogni persona colpita oltre la prima aggiunge l'8%. Da noi c'è già
    l'Escalation, +5% dalla terza, fino al 25%.

## Composizione di una squadra di 20

5 tank, 4 healer, 3 support, 8 DPS (4 da vicino, 4 da lontano).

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

Anche qui il riferimento è BAPBAP: forme piatte e arrotondate, su un viola quasi
nero, senza pixel.

*   **Spell:** dischi con un anello del colore della runa. La ricarica si chiude come
    un orologio.
*   **Sulla testa:** nome chiaro con l'ombra, barra della vita spessa, verde per me,
    azzurra per gli alleati, rosa per i nemici.
*   **Icone:** quelle di prima, ridisegnate lisce da `tools/atlas/src/smooth.rs`.
*   **Ritratti:** fotografie dei modelli.
*   **Caratteri:** Lilita One per titoli, nomi e danni, Asap Condensed per il resto.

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
