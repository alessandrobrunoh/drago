# Arsenale

* **Autore:** Alessandro Bruno
* **Data:** 2026-12-31
* **Stato:** nel gioco. I numeri sono valori di partenza, ancora da misurare nelle battaglie

## La scelta

Tre armi, quattro rune, un solo elmo, una sola armatura e un solo paio di scarpe.

L'arma decide **come** si combatte: da vicino, da lontano, con i cerchi a terra. La runa
decide **a cosa serve** chi la porta. La stessa spell, con un'altra runa, fa il lavoro di un
altro ruolo: si impara un'arma e si possono fare quattro mestieri.

Tutto si legge dalle definizioni in `crates/content/src/spells` e
`crates/content/src/items`. Se questa pagina e il codice non dicono la stessa cosa, vale il
codice. Come funziona una spell in generale è in [combattimento.md](combattimento.md).

## Le quattro rune

| Runa | Ruolo | Cosa fa la stessa spell |
|---|---|---|
| Fuoco | Danno | Colpisce quasi tre volte più forte e spesso lascia Bruciatura runica |
| Pietra | Difesa | Fa poco danno, ma stordisce, silenzia, rallenta, indebolisce e protegge chi la usa. Attira i nemici |
| Sacra | Cura | Cura i compagni e fa poco danno. Le spell grandi tolgono anche un debuff |
| Arcana | Supporto | Dà scudi ai compagni e segna i nemici, che subiscono più danno |

Senza runa l'arma funziona lo stesso: fa poco più di un terzo del danno del Fuoco e tiene i
suoi controlli.

### Gli effetti delle rune

| Effetto | Cosa fa | Durata |
|---|---|---|
| Bruciatura runica | 10 danni magici al secondo per livello, fino a 3 livelli | 4 s |
| Corazza di pietra | −10% danno subito per livello, fino a 3 livelli | 6 s |
| Indebolito runico | −15% danno fatto | Secondo la spell |
| Marchio arcano | +8% danno subito. Uno solo per bersaglio | 4 s, o secondo la spell |
| Flusso | +10% danno e cure fatte | 4 s, o secondo la spell |
| Scudo arcano | Assorbe danno. Finché regge **non si può essere storditi** | 4 s |
| Scudo | Assorbe danno e basta | 3 s |
| Crivellato | −3% alle due difese per livello, fino a 3 livelli. Lo lascia la Freccia perforante, con ogni runa | 5 s |

### Stordimenti e silenzi

| Spell | Senza runa | Fuoco | Pietra | Sacra | Arcana |
|---|---:|---:|---:|---:|---:|
| Fendente dall'alto, stordisce | 1,5 s | 1 s | 1,8 s | — | — |
| Freccia dal cielo, stordisce | 2 s | 1 s | 2 s | — | — |
| Meteorite, stordisce | — | — | 1,2 s | — | — |
| Taglio del silenzio, silenzia | 2 s | 1,2 s | 2,5 s | — | — |

Pietra li ha pieni, Fuoco più corti, Sacra e Arcana non ne hanno. Nessuno stordimento dura
più di 2 secondi.

## Le armi

Ogni arma ha cinque spell: due da scegliere per la Q, due per la W, una per la E. La prima
di ogni gruppo è quella di chi non ha ancora scelto.

| Arma | `key` | Attacco automatico, tier 1 / 2 / 3 | Ogni | Portata | Ricetta |
|---|---|---|---:|---:|---|
| Spada | `runic_sabre` | 40 / 48 / 57 fisici | 1 s | 3 | 8 metallo, 2 legno |
| Arco | `runic_longbow` | 34 / 41 / 49 fisici | 1 s | 8 | 6 legno, 4 pietra |
| Bastone da mago | `runic_rod` | 34 / 41 / 49 magici | 1,1 s | 7 | 6 legno, 4 metallo |

I materiali sono quelli del tier dell'oggetto. Il tier 2 aggiunge l'8% al danno e alle cure,
il tier 3 il 17%. La **Spada di legno** (`wooden_sword`) ha le stesse spell della Spada,
colpisce per 34 ogni secondo con portata 2 e non prende rune.

Nelle tabelle che seguono:

*   le distanze sono in caselle e i tempi in secondi;
*   il danno è quello prima delle statistiche di chi colpisce e delle difese di chi subisce;
*   i compagni sono il gruppo o la squadra, chi lancia compreso se è nell'area;
*   una Q con la runa Sacra ha ricarica 2, lancio 0,35 e costo 6, salvo dove è scritto altro.

### Spada

| Tasto | Spell (`key`) | Mira e portata | Ricarica | Lancio | Mana |
|---|---|---|---:|---:|---:|
| Q | Colpo netto (`runic_strike`) | Un nemico scelto entro 3 | 2,5 | subito | 0 |
| Q | Giro di lama (`runic_spin`) | Cerchio di 3 attorno a sé | 2,5 | subito | 0 |
| W | Fendente dall'alto (`runic_overhead`) | Linea 4×2 | 16 | subito | 30 |
| W | Danza della lama (`runic_dance`) | Corsa di 6 caselle con tre giri, cerchio di 2,5 | 18 | 0,9 canalizzati | 30 |
| E | Taglio del silenzio (`runic_hush`) | Cono di 5, 110° | 35 | subito | 45 |

| Spell | Senza runa | Fuoco | Pietra | Sacra | Arcana |
|---|---|---|---|---|---|
| Colpo netto | 90 danni | 245, Bruciatura | 95, Indebolito 3 s, una Corazza a sé | 75, cura 190 ai compagni entro 4 dal nemico | 80, Marchio 3 s, Scudo 80 ai compagni entro 4 dal nemico. 4 mana |
| Giro di lama | 55 danni | 145, Bruciatura | 55, Scudo 30 per ogni nemico colpito, una Corazza | Cerchio di 4: 45, cura 170 | Cerchio di 4: 50, Scudo 80. 4 mana |
| Fendente dall'alto | 170, stordisce 1,5 s | 450, stordisce 1 s | 170, stordisce 1,8 s | 110, cura 320 e toglie un debuff entro 4 da sé | 130, Marchio 4 s, Scudo arcano 200 entro 4 da sé |
| Danza della lama, ogni giro | 60 danni | 160 | 60, rallenta 1 s, una Corazza | Cerchio di 3,5: 40, cura 120 | Cerchio di 3,5: 45, Flusso, Scudo arcano 170 |
| Taglio del silenzio | 240, silenzia 2 s | 700, silenzia 1,2 s, Bruciatura | 250, silenzia 2,5 s, Indebolito 4 s | 160, cura 420 entro 5 da sé | 190, toglie i buff, Marchio 5 s, Scudo arcano 280 entro 5 da sé |

I giri della Danza partono uno ogni 0,4 secondi. Uno stordimento, un silenzio o il tasto S
fermano i giri che mancano e la corsa. Un ordine di camminare no.

### Arco

| Tasto | Spell (`key`) | Mira e portata | Ricarica | Lancio | Mana |
|---|---|---|---:|---:|---:|
| Q | Freccia multipla (`runic_fan`) | Cono di 7, 45°: prende tutti | 2,5 | subito | 0 |
| Q | Freccia perforante (`runic_arrow`) | Freccia che attraversa, portata 9 | 2,5 | subito | 0 |
| W | Freccia dal cielo (`runic_sky_arrow`) | Punto entro 9, cerchio di 3, cade dopo 0,2 | 18 | subito | 30 |
| W | Frecce esplosive (`runic_explosive_arrows`) | Su di sé | 24 | subito | 30 |
| E | Freccia demoniaca (`runic_demon_arrow`) | Freccia larga 2 che attraversa, portata 11 | 35 | subito | 45 |

| Spell | Senza runa | Fuoco | Pietra | Sacra | Arcana |
|---|---|---|---|---|---|
| Freccia multipla | 60, rallenta 1 s | 165, rallenta 1 s, Bruciatura | 60, rallenta 1,5 s, una Corazza | 50, rallenta 1 s, cura 180 | 60, rallenta 1 s, Scudo 80. 4 mana |
| Freccia perforante, sempre con Crivellato | 70 danni | 185, Bruciatura | 70, Indebolito 3 s, una Corazza | 55, cura 200 | 65, Marchio 3 s |
| Freccia dal cielo | 160, stordisce 2 s | 430, stordisce 1 s | 150, stordisce 2 s | 100, cura 330 e toglie un debuff | 120, Scudo arcano 200 |
| Frecce esplosive, ogni scoppio | 20 danni | 50 | 18, rallenta 1 s | Cura 45 ai compagni | 15, Marchio 3 s |
| Freccia demoniaca | 230 danni | 680, Bruciatura | 240, spinge di 2,5, Indebolito 4 s | 150, cura 400 | 190, toglie i buff, Marchio 5 s, Scudo arcano 260 |

*   **Frecce esplosive.** Le prossime **10** frecce che vanno a segno, entro 15 secondi,
    scoppiano entro 5 caselle da ogni nemico colpito. Valgono l'attacco automatico, la Q e la
    E. Una freccia che ne colpisce tanti conta una volta sola, quindi conviene usarle con la
    Freccia multipla in mezzo a un gruppo.
*   **Freccia demoniaca.** Cresce con chi attraversa: ×1 il primo, ×1,15 il secondo, ×1,3 il
    terzo, ×2 dal quarto in poi. La cura cresce meno: ×1, ×1,1, ×1,2, poi ×1,3.
*   Le frecce che attraversano curano e proteggono i compagni che incontrano, **non** chi le
    ha tirate.

### Bastone da mago

| Tasto | Spell (`key`) | Mira e portata | Ricarica | Lancio | Mana |
|---|---|---|---:|---:|---:|
| Q | Sfera (`runic_orb`) | Un bersaglio scelto entro 8 | 2,5 | 0,2 camminando | 0 |
| Q | Cerchio (`runic_circle`) | Punto entro 8, cerchio di 3, dura 4 s | 5 | 0,2 camminando | 5 |
| W | Muro (`runic_barrier`) | Muro 7×0,6 davanti a sé, dura 5 s | 18 | 0,35 | 30 |
| W | Fire Art (`runic_fire_art`) | Un bersaglio scelto entro 9 | 20 | 0,5, poi 3 canalizzati | 35 |
| E | Meteorite (`runic_meteor`) | Punto entro 9, cerchio di 4, cade dopo 0,7 | 38 | 0,5 | 50 |

| Spell | Senza runa | Fuoco | Pietra | Sacra | Arcana |
|---|---|---|---|---|---|
| Sfera | 85 danni | 235, Bruciatura | 90, Indebolito 3 s, una Corazza a sé | Su un **compagno**: cura 270 | 80, Marchio 4 s, Scudo 80 ai compagni entro 3 dal nemico. 4 mana |
| Cerchio, ogni secondo | 30 danni | 85 | 30, rallenta 1,2 s | Cerchio di 4: cura 85. Ricarica 4,5, lancio 0,35, 8 mana | Non resta a terra: 70 danni e Scudo arcano 160 per 3 s, subito. Ricarica 8, 10 mana |
| Muro, una volta a persona | 130 danni | 380, Bruciatura 6 s | I nemici non passano | Cura 300 e toglie un debuff | Toglie i buff ai nemici. Flusso e Scudo arcano 200 ai compagni |
| Fire Art, ogni volta sul bersaglio | 25 danni | 70 | 30, Indebolito 2 s | Su un **compagno**: cura 80 | Su un **compagno**: Scudo arcano 180 |
| Fire Art, il cerchio ogni secondo | 16 danni | 45 | 18, rallenta 1,2 s | Cerchio di 3,5: cura 50 | 20 danni ai nemici, Flusso 1,2 s ai compagni |
| Meteorite | 280 danni | 820, Bruciatura | 290, stordisce 1,2 s, Indebolito 4 s | Cerchio di 4,5: 180, cura 450 e toglie un debuff | 220, Marchio 5 s, Scudo arcano 300 |

*   **Fire Art.** Una volta al secondo, per tre volte, colpisce il bersaglio e apre un cerchio
    sotto di lui. Ogni cerchio ha raggio 3, dura 3 secondi e si somma agli altri: chi resta
    fermo li prende tutti e tre. Il danno pieno è 3 volte quello del bersaglio e 9 volte
    quello del cerchio: 615 con il Fuoco. Se il lancio si interrompe, i cerchi già aperti
    restano.
*   **Meteorite.** Si vede arrivare: mezzo secondo di lancio e sette decimi di caduta.
*   **Muro.** Si apre a una casella e mezza da chi lo lancia. Conta la prima volta che una
    persona lo tocca.

## Elmo, armatura e scarpe

Un solo pezzo per posto, in tre tier. L'elmo fa scegliere fra tre spell, le scarpe fra due,
l'armatura ne ha una.

| Tasto | Pezzo | Spell (`key`) | Ricarica | Mana | Cosa fa |
|---|---|---|---:|---:|---|
| R | Elmo | Scudo vitale (`vital_shield`) | 30 | 15 | Uno scudo del 50% della propria vita massima per 5 s |
| R | Elmo | Purificazione (`purification`) | 25 | 15 | Toglie tutti i debuff a sé e ai compagni entro 3. Si usa anche da storditi |
| R | Elmo | Concentrazione (`concentration`) | 45 | 0 | Due secondi fermi, e intanto le ricariche corrono cinque volte più veloci |
| D | Armatura | Bolla protettiva (`bubble`) | 35 | 25 | Un cerchio di 5 che resta dove si apre per 6 s. Chi ci sta dentro ha +60% alle due difese e riceve il 30% di cure in più |
| F | Scarpe | Capriola (`roll`) | 20 | 10 | Uno scatto di 4,5 caselle in 0,5 s in cui niente di nemico colpisce, poi +30% di velocità per 5 s |
| F | Scarpe | Corsa (`rush`) | 30 | 10 | +80% di velocità e ricariche più corte del 33% per 5 s |

La Bolla è del gruppo, non di chi la apre: i compagni vi entrano, chi esce la perde dopo 0,7
secondi. Concentrazione vale circa dieci secondi di ricarica in meno per ogni spell, la sua
compresa, ma chi la usa resta fermo e si può interrompere.

| Pezzo (`key`) | Vita | Mana | Mana al secondo | Danno e cure | Le due difese | Velocità | Ricetta |
|---|---|---|---|---|---|---|---|
| Elmo (`plate_helmet`) | 110 / 150 / 200 | 30 / 45 / 60 | 0,4 / 0,6 / 0,9 | 1 / 2,5 / 4% | 5 / 7 / 10 | — | 5 metallo, 2 legno |
| Armatura (`plate_armor`) | 280 / 380 / 500 | 40 / 60 / 85 | 0,6 / 0,9 / 1,3 | 2 / 4 / 6% | 9 / 13 / 18 | — | 9 metallo, 4 legno |
| Scarpe (`plate_boots`) | 110 / 150 / 200 | 20 / 30 / 45 | — | 1 / 2 / 3% | 4 / 6 / 8 | 5 / 7 / 9% | 3 metallo, 4 legno |

Tutti vestono uguale, quindi il ruolo si legge dalla runa e dall'arma, non dai vestiti.

### Il personaggio intero

| | Vita | Mana | Mana al secondo | Danno | Difese | Velocità |
|---|---:|---:|---:|---:|---:|---:|
| Senza niente | 1000 | 200 | 3,5 | 100% | 10 | 4 |
| Nuovo, tutto di tier 1 | 1500 | 290 | 4,5 | 104% | 28 | 4,2 |
| Tutto di tier 3 | 1900 | 390 | 5,7 | 130% | 46 | 4,36 |

Con 28 di difesa arriva il 78% del danno, con 46 il 68%.

Chi comincia ha l'elmo, l'armatura e le scarpe di tier 1 e un cavallo. In mano ha una Spada
con la runa del Fuoco, nello zaino un Arco con il Fuoco e un Bastone da mago con la runa
Sacra: può provare subito danno da vicino, danno da lontano e cura.

## Come sono scelti i numeri

*   **Il danno del Fuoco e la cura della Sacra stanno vicini.** Accanto a un'arma che fa 200
    c'è una cura da 200-300, così chi cura può rispondere a un colpo.

    | Spell | Danno con il Fuoco | Cura con la Sacra |
    |---|---:|---:|
    | Colpo netto | 245 | 190 |
    | Giro di lama | 145 | 170 |
    | Freccia multipla | 165 | 180 |
    | Freccia perforante | 185 | 200 |
    | Sfera | 235 | 270 |
    | Fendente dall'alto | 450 | 320 |
    | Freccia dal cielo | 430 | 330 |
    | Muro | 380 | 300 |
    | Taglio del silenzio | 700 | 420 |
    | Freccia demoniaca | 680 | 400 |
    | Meteorite | 820 | 450 |

    Le Q di cura costano mana e si ricaricano un po' prima. Sulle W e sulle E il danno supera
    la cura: per salvare qualcuno serve anche uno scudo, la Bolla o spostarsi.
*   **La Pietra fa poco danno.** Poco più di un terzo del Fuoco. In cambio ferma, protegge
    chi la usa e indebolisce chi ha davanti.
*   **Il danno massimo è circa 3.000.** È quello di un personaggio tutto di tier 3 che usa le
    spell grandi una volta e riempie il resto con la Q, prima delle difese. Per la Spada con
    il Fuoco, in circa dieci secondi: Danza 480, Taglio 700 e quattro Colpi netti 980 fanno
    2.160, che con il 30% in più diventano 2.800. Gli attacchi automatici fanno il resto.
*   **Un paio di spell possono mettere a terra, ma non in un istante.** Contro un altro
    personaggio di tier 3 un Meteorite toglie circa 730 dei suoi 1.900 punti vita e una Fire
    Art intera circa 550: insieme due terzi della vita. Il resto lo fanno le Q. Chi subisce
    ha il tempo di usare lo Scudo vitale, la Capriola o di uscire dai cerchi.
*   **Gli stordimenti sono di chi difende.** Il Fuoco ne ha di corti, perché chi fa più danno
    non deve anche tenere fermo il bersaglio. Con l'Arcana si risponde: finché lo Scudo
    arcano regge non si può essere storditi. Rompere lo scudo riapre la strada.
*   **I controlli si consumano.** Lo stesso controllo sulla stessa persona dura la metà, poi
    un quarto, poi non prende più, per 15 secondi. I rallentamenti di queste spell tengono al
    massimo 6 secondi su 10. Le regole sono in
    [combattimento.md](combattimento.md#equilibrio-tra-gruppi).

I conti qui sopra sono fatti a mano sui valori delle definizioni. Vanno confermati con le
battaglie simulate di `cargo run --features dev --example clash -- 20 --numbers 20`,
raccontate in [arena3d.md](arena3d.md#il-simulatore).

## Gli oggetti di prima

Nel gioco c'è un solo oggetto per tipo. La migrazione `0020_one_item_per_kind.sql` converte,
a parità di tier, ogni altra arma runica nella Spada, nell'Arco o nel Bastone da mago e ogni
altro elmo, armatura e paio di scarpe nel pezzo che resta. Chiude anche gli ordini di mercato
su quegli oggetti e azzera le spell scelte.

## Alternative scartate

| Alternativa | Perché no |
|---|---|
| Tante armi con spell simili | In venti contro venti non si riconoscono, e ognuna va bilanciata con quattro rune |
| Vestiti diversi per ogni ruolo | Il ruolo è già nella runa. Due scelte che dicono la stessa cosa creano combinazioni sbagliate |
| Una runa che cambia solo i numeri | Sarebbero quattro forze della stessa spell, non quattro ruoli |
| Stordimenti uguali con ogni runa | Chi fa più danno terrebbe anche fermo il bersaglio, e la difesa non servirebbe |
