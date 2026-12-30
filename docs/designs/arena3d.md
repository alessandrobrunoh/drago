# Il gioco in 3D: prima parte, 20 contro 20

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-30

--------------------------------------------------------------------------------

## Overview

Il gioco passa al 3D con Three.js, nel browser. Le regole restano in Rust: sono
le stesse del server, compilate in WebAssembly. Cambia solo chi le disegna.

La prima parte è una battaglia 20 contro 20 giocabile, con quattro ruoli legati
alle rune. Il client Bevy continua a funzionare finché il 3D non fa tutto ciò che
fa lui.

## Goals

*   Una battaglia 20 contro 20 a 60 fotogrammi al secondo a 1920x1080 sul Mac M1.
*   Si entra scegliendo ruolo e arma. Gli altri 39 li muove il computer.
*   Da lontano si capisce chi è tank, DPS, healer o support, e di che squadra è.
*   Ogni runa fa una cosa diversa, non la stessa con numeri diversi.

## Non-Goals

Vengono dopo, in quest'ordine: gioco online dal browser, mondo aperto e città,
drago e dungeon, inventario, mercato e gilde.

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
    R["crates/rules + crates/content"] --> C["crates/clash: battaglia e bot"]
    C --> W["apps/arena: WebAssembly"]
    C --> E["examples/clash: vecchia finestra e numeri"]
    W --> S["game/src/sim"]
    S --> M["game/src/main.ts"]
    M --> V["scene: personaggi, terreno, camera"]
    M --> X["vfx: spell"]
    M --> H["hud: interfaccia"]
```

| Cartella | Contenuto |
|---|---|
| `crates/clash` | Campo, armate, capitani e bot, tolti dall'esempio `clash`. Dipende solo da `drago-rules` |
| `apps/arena` | Libreria WebAssembly: avvia la battaglia, avanza, riceve comandi, dà lo stato |
| `game/src/protocol.ts` | Che cosa passa tra regole e grafica. Il lato Rust deve corrispondere |
| `game/src/contracts.ts` | Che cosa offre ogni parte della grafica alle altre |

*   **Passi:** la simulazione fa 60 passi al secondo. Il disegno interpola tra gli
    ultimi due.
*   **Dati:** i personaggi viaggiano in un `Float32Array`, il resto in eventi JSON.
*   **Assi:** una casella `(x, y)` delle regole sta in `(x, 0, y)` in Three.js. La
    camera guarda da `(+x, su, +y)`, quindi gli Azzurri stanno a sinistra e i Rossi
    a destra.
*   **Online:** lo stesso protocollo potrà arrivare dal server con un WebSocket. Per
    questo la grafica conosce solo `Simulation`, non il WebAssembly.

### Aspetto

Modelli low poly [KayKit](https://github.com/KayKit-Game-Assets), licenza CC0, con
scheletro e animazioni. Il ruolo si legge dalla sagoma, la runa dal colore di arma
ed effetti, la squadra dall'anello a terra e dalla barra della vita.

| Runa | Sagoma | Colore |
|---|---|---|
| Pietra | Cavaliere con scudo | `#D19C60` |
| Fire | Barbaro da vicino, incappucciato con l'arco, mago con la verga | `#FF7926` |
| Holy | Mago chiaro, con aureola | `#FFDA38` |
| Arcana | Mago scuro, con glifi che gli girano attorno | `#A56BFF` |

Azzurri `#3FA7FF`, Rossi `#FF4A4A`.

### Prestazioni

| Voce | Limite |
|---|---|
| Un passo della simulazione in WebAssembly | 4 ms in media |
| Chiamate di disegno | 300 |
| Ombre | Una sola luce, mappa 2048, solo sul campo |
| Effetti | Riusati da una riserva: niente oggetti nuovi durante la battaglia |

La vibrazione della camera è leggera, solo per i colpi grossi vicini al proprio
personaggio, e si può spegnere.

## Comandi

Quelli di oggi: clic destro cammina, clic sinistro attacca, `Q W E` arma, `R D F`
elmo, armatura e scarpe, `S` ferma, `Spazio` attacca il nemico più vicino al mouse.
La rotella avvicina la camera.
