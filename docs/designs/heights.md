# Altezze e trasparenza

*   **Author:** Alessandro Bruno
*   **Status:** Implemented
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Il mondo aperto ha colline e montagne con pareti, piani sovrapposti e scalinate.
Alberi, rocce, torri e bordi del terreno alto diventano trasparenti quando
coprono qualcuno. Sull'isola delle battaglie la torre in mezzo sta su un
bastione, e muri in rovina fanno da riparo.

## Goals

*   Terreno alto e basso che contano: ci si sale solo dalle scale.
*   Il proprio personaggio è sempre visibile, anche dietro a un ostacolo.
*   Nessun costo per chi disegna mappe piane e nessun dato in più in rete.

## Non-Goals

*   Saltare o cadere da una parete.
*   Ponti e grotte: ogni casella ha una sola altezza.
*   Vantaggi in danno o portata per chi sta in alto.

## Le altezze

Le regole restano in due dimensioni. L'altezza di una casella decide due cose:
con quali vicine è collegata e di quanto si disegna più in alto.

| Misura | Valore |
|---|---|
| Un passo | 12 pixel |
| Un piano | 2 passi, cioè 24 pixel |
| Altezza massima | 3 piani |
| Una scalinata | Larga 3 caselle (4 sull'isola), lunga 2, un passo ciascuna |

Altezza e scala stanno nei bit liberi della casella. Due caselle vicine sono
collegate se i loro bordi in comune sono alla stessa altezza
(`crates/rules/src/world/heights.rs`). Movimento, ricerca del percorso e scatti
usano questa sola regola.

Le scale scendono soltanto verso il basso dello schermo. Una scala sul retro di
una montagna sarebbe coperta dalla montagna stessa.

### I bordi curvi

Il bordo di un piano non segue i lati delle caselle: è una curva
(`crates/rules/src/world/edges.rs`).

1.  Ogni casella vicina a un bordo vale un po' più o un po' meno del suo piano,
    in base a quelle intorno. Si ripete 16 volte, e gli angoli si sciolgono.
2.  Sulla roccia si aggiunge un'ondulazione. La muratura resta regolare.
3.  Il bordo passa dove il valore è a metà fra un piano e l'altro.

La curva non toglie mai il centro di una casella, perché i percorsi vanno da un
centro all'altro; accanto alle scale resta dritta. Si calcola una volta sola,
quando nasce la mappa, e occupa un byte per casella: circa 0,8 MB in tutto.

Regole e disegno usano la stessa curva, quindi ci si ferma dove si vede il bordo.
Il client taglia le caselle attraversate da un bordo in colonne larghe un pixel
(`crates/client/src/render/tiles.rs`). Nello stesso modo arrotonda sentieri,
confini tra le zone e costa dell'isola, che però sono solo disegnati.

### Combattimento

Le spell ravvicinate, con portata fino a 3 caselle, non attraversano una parete
né un muro. Tutte le altre sì: chi tira con l'arco dall'alto colpisce chi sta
sotto, e viceversa. Nemici e drago conoscono la regola e, se la parete li ferma,
prendono le scale.

### Le montagne

`crates/rules/src/world/mountains.rs` le alza dopo aver creato zone, sentiero e
vegetazione. Stanno lontane dal sentiero, dalla partenza e dall'arena, sono più
frequenti e più alte tra le rocce, e ce n'è sempre una vicino alla partenza.

Ogni piano è un cerchio irregolare e ha almeno una scala: senza, non viene
costruito. Un test controlla che ogni punto alto della mappa pubblicata si possa
raggiungere.

Client e server calcolano la mappa dallo stesso seme. Per questo cambiare le
montagne cambia anche la versione del protocollo in `crates/rules/src/net.rs`.

### L'isola delle battaglie

La torre in mezzo sta su un bastione alto un piano e largo 15 caselle. Il cerchio
da conquistare è tutto là sopra: da sotto non si può prendere. Ogni squadra ha la
sua scala.

Muri in rovina fermano chi cammina e i colpi ravvicinati, non frecce e magie. Chi
ci sta dietro li vede trasparenti.

Le due metà dell'isola sono una lo specchio dell'altra, lungo la linea delle tre
torri. Con le scale rivolte sempre verso il basso dello schermo, girarla di mezzo
giro darebbe a una squadra una scala coperta dal bastione.

## La trasparenza

Ogni immagine che può nascondere qualcuno dichiara lo spazio che occupa sullo
schermo (`crates/client/src/render/cover.rs`). Se un personaggio è dietro e le
due aree si toccano, l'immagine sfuma in 0,2 secondi.

| Chi è dietro | Opacità |
|---|---|
| Il proprio personaggio | 25% |
| Altri giocatori, nemici, oggetti a terra | 50% |

Il terreno è disegnato a grandi pezzi, sotto a tutti i personaggi. Le caselle sul
bordo posteriore delle alture si disegnano una seconda volta sopra a chi ci
cammina dietro, e solo in quel momento.

## Alternatives Considered

*   **Bordi lungo i lati delle caselle.** Più semplice, ed era la prima versione:
    le montagne sembravano fatte di blocchi.
*   **Terza dimensione nelle regole.** Permetterebbe ponti e salti, ma
    cambierebbe posizioni, collisioni, spell e dati in rete.
*   **Sagoma colorata del personaggio sopra agli ostacoli.** Mostra dove si è, ma
    non ciò che sta intorno, come un nemico dietro allo stesso albero.
*   **Far sparire del tutto gli ostacoli.** Non si vedrebbe più che cosa blocca il
    passaggio.
