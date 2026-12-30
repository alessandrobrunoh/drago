# Gioco d'azione isometrico in pixel art (nome provvisorio)

*   **Author:** Alessandro Bruno
*   **Status:** Proposed
*   **Date:** 2026-12-25

--------------------------------------------------------------------------------

## Overview

Un gioco d'azione per giocatore singolo, scritto in Rust con Bevy. Riprende da
Albion Online la prospettiva isometrica, il movimento punta e clicca e l'idea
che l'equipaggiamento decida le spell disponibili. Lo stile visivo è pixel art,
con Drakantos come riferimento per palette, contorni, luci ed effetti.

Il giocatore preme Play, esplora una mappa aperta, combatte nemici piccoli e
affronta un drago. Quando il drago muore si apre la cassa che custodiva. Dentro
ci sono le scaglie con cui si crea un'arma che lancia il suo stesso soffio di
fuoco. Dopo 60 secondi il drago ricompare.

## The Problem

L'autore vuole un gioco con il combattimento di Albion Online e la grafica di
Drakantos, da sviluppare e giocare sul proprio computer. Tre difficoltà guidano
le scelte di questo documento:

1.  **Memoria limitata.** Il computer è un Mac M1 con 16 GB di RAM e circa 37 GB
    liberi su disco. Pesano sia la compilazione di Bevy sia le texture caricate
    durante il gioco. `Cargo.toml` agisce soprattutto sulla prima.
2.  **Spell usate da chiunque.** Giocatore, nemici e drago devono poter lanciare
    la stessa spell con lo stesso codice. Se il combattimento nasce con regole
    separate per giocatore e nemici, unirle dopo richiede di riscriverlo.
3.  **Tanti fotogrammi coerenti.** Ogni personaggio ha centinaia di fotogrammi,
    visti da più lati. Se proporzioni e dettagli cambiano dall'uno all'altro, le
    animazioni tremano. Sono quindi il rischio principale del progetto.

## Goals

### Mondo e movimento

*   Una schermata iniziale con il pulsante Play, che porta nel mondo di gioco.
*   Prospettiva isometrica come Albion Online, con terreno a rombi larghi il
    doppio della loro altezza.
*   Un'unica mappa senza caricamenti intermedi, con alberi, rocce e vegetazione.
    Attraversarla a piedi richiede circa 3 minuti.
*   Movimento punta e clicca: il personaggio va dritto verso il punto scelto e
    si ferma contro muri e dislivelli. La strada per girarci intorno la sceglie il
    giocatore.

### Equipaggiamento e inventario

*   Un inventario con sei posti equipaggiabili: arma, elmetto, armatura, scarpe,
    cavalcatura, descritta in [mounts.md](mounts.md), e attrezzo per raccogliere,
    descritto in [city.md](city.md). Gli oggetti si spostano trascinandoli e
    mostrano una scheda con statistiche e spell.
*   Quattro armi: tre disponibili dall'inizio e una che si crea con le scaglie
    della cassa del drago. Ogni arma ha una spell primaria (Q), una secondaria
    (W) e una ultimate (E).
*   Almeno due oggetti diversi per elmetto, armatura e scarpe. Ogni pezzo fa
    scegliere una spell tra due, lanciata con R, D e F.
*   I nemici piccoli lasciano pezzi di equipaggiamento.

### Combattimento

*   Una spell è definita una volta sola. Chiunque può lanciarla, e il codice che
    la esegue non controlla se chi la lancia è il giocatore, un nemico o il
    drago. Danni e cure dipendono dalle statistiche di chi la lancia.
*   Sono presenti spell ad area, spell a bersaglio, cure, buff, debuff, stun e
    rimozione dei debuff (cleanse).
*   Buff e debuff possono aumentare o ridurre i danni inflitti e quelli subiti.
*   Il giocatore sceglie come parte una spell: appena preme il tasto, nel punto del
    mouse e senza anteprima; lasciando il tasto; oppure confermando con un clic. Negli
    ultimi due casi vede prima gittata e area. Se manca il bersaglio, un avviso lo
    dice e la spell non parte.
*   Le spell su se stessi partono subito e non fermano chi le lancia.
*   Se il giocatore muore, rinasce al punto di partenza e il drago recupera tutta la
    vita. Il suo equipaggiamento resta a terra dov'è caduto: vedi [loot.md](loot.md).

### Nemici e boss

*   Almeno tre tipi di nemici piccoli, ognuno con una o due spell.
*   Un drago con barra della vita dedicata, almeno quattro spell e
    un'animazione di morte. Resta nella sua arena.
*   Una cassa dietro al drago, chiusa finché è vivo. Aprendola si
    possono trascinare gli oggetti nell'inventario.
*   La cassa contiene le scaglie per creare un'arma la cui ultimate è il soffio di
    fuoco del drago.
*   Il drago ricompare 60 secondi dopo la morte, e a ogni uccisione la cassa si
    riempie di nuovo.

### Limiti misurabili

Sono obiettivi. Le misure fatte finora sono in "Memoria durante il gioco" e
"Compilazione".

*   Meno di 500 MB di RAM occupati dal gioco dopo aver attraversato tutta la
    mappa e combattuto il drago.
*   60 fotogrammi al secondo a 1920x1080 sul Mac M1, con il drago e 20 nemici
    piccoli attivi.
*   La compilazione da zero termina sul Mac M1 da 16 GB senza usare lo swap, con
    l'editor aperto.
*   Una partita da Play al primo drago sconfitto dura 15-20 minuti.

## Non-Goals

Questo documento descrive la prima versione, per un solo giocatore. Multiplayer,
login e salvataggi sono arrivati dopo e sono descritti in
[multiplayer.md](multiplayer.md). Città, creazione degli oggetti e raccolta sono in
[city.md](city.md).

Gli elenchi dei file riportano la disposizione di allora. Oggi ciò che era in
`src/` si trova in:

*   `crates/content/src/`: spell, oggetti e personaggi, un file ciascuno, come
    descritto in [content.md](content.md).
*   `crates/rules/src/`: le regole.
*   `crates/client/src/`: disegno, interfaccia, suoni e comandi.
*   `apps/client/`: l'avvio, `assets/` ed `examples/`.

*   **Multiplayer.** Nella prima versione il gioco è offline.
*   **Armature visibili sul personaggio.** Solo l'arma cambia l'aspetto. Rendere
    visibile ogni pezzo richiederebbe di ridisegnarlo per ogni animazione.
*   **Salvataggi.** Chiudendo una partita in solitaria si perdono i progressi.
    Restano solo le impostazioni.
*   **Commercio, missioni e livelli di esperienza.**
*   **Pubblicazione su Steam o altri store.**
*   **Copiare immagini, nomi o testi di Albion Online e Drakantos.** Sono
    riferimenti di stile e di meccaniche, e tutta la grafica è originale.

## Open Questions

*   **I suoni piacciono all'orecchio?** I test controllano che non siano muti o
    distorti e che non abbiano scatti all'inizio, alla fine o nei cicli. Timbro
    e volumi relativi vanno ascoltati giocando.

## Critical User Journeys (CUJs)

### CUJ 1: Dalla schermata iniziale al primo combattimento

*   **Given**: Il gioco è avviato e mostra la schermata iniziale.
*   **When**: Il giocatore preme Play, sceglie un'arma, clicca sul terreno per
    muoversi e lancia una spell contro un nemico piccolo.
*   **Then**: Il personaggio va dritto dove è stato cliccato, l'anteprima mostra
    gittata e area, la spell colpisce solo chi si trova nell'area indicata e il nemico
    risponde con le proprie spell.

### CUJ 2: Sconfiggere il drago e usare la sua spell

*   **Given**: Il giocatore è nell'arena, il drago è vivo e la cassa è chiusa.
*   **When**: Il giocatore uccide il drago, apre la cassa, trascina le scaglie
    nell'inventario, crea la Lancia in città, la equipaggia e lancia la ultimate.
*   **Then**: Il drago mostra l'animazione di morte e la sua barra della vita
    scompare. La ultimate esegue la stessa definizione di soffio di fuoco usata
    dal drago, con i danni calcolati sulle statistiche del giocatore. Il drago
    ricompare 60 secondi dopo la morte.

### CUJ 3: Subire e rimuovere un debuff

*   **Given**: Il giocatore indossa un pezzo con una spell di cleanse pronta.
*   **When**: Un nemico gli applica un debuff che aumenta i danni subiti e il
    giocatore lancia il cleanse.
*   **Then**: Il debuff scompare, i danni subiti tornano al valore normale e i
    buff attivi restano.

### CUJ 4: Morire contro il drago

*   **Given**: Il drago ha perso parte della vita.
*   **When**: La vita del giocatore arriva a zero.
*   **Then**: Il giocatore rinasce al punto di partenza con inventario ed
    equipaggiamento intatti, senza buff o debuff attivi, e il drago torna a vita
    piena.

## Technical Plan (Architecture)

### Struttura generale

Il gioco è un solo programma Rust, diviso in moduli. Le regole di gioco non
conoscono immagini e interfaccia, quindi si possono provare con test automatici
senza aprire una finestra.

```mermaid
flowchart TD
    I["Input: mouse e tastiera"] --> R["Regole di gioco"]
    N["Intelligenza di nemici e drago"] --> R
    M["Mappa generata"] --> R
    O["Oggetti e inventario"] --> R
    R --> D["Disegno: sprite ed effetti"]
    R --> U["Interfaccia: vita, spell, inventario, cassa"]
```

Le regole avanzano a 60 passi fissi al secondo, separati dai fotogrammi
disegnati. Un rallentamento grafico non cambia durata degli stun e danni.

### Spazio e disegno

Posizioni, distanze e aree si calcolano su un terreno piano, dove un'unità
corrisponde al lato di una casella. Solo il disegno converte quel terreno nella
vista isometrica:

```text
schermo_x = (x - y) * 24 pixel
schermo_y = (x + y) * 12 pixel   (verso il basso)
```

Ogni casella è un rombo di 48x24 pixel. La telecamera ingrandisce la scena di un
numero intero di volte, il più piccolo che mostra al massimo 270 righe: quattro
volte a 1920x1080. I pixel del disegno restano quindi tutti della stessa
dimensione.

La rotella del mouse cambia quel numero di uno alla volta, tra 120 righe e al
massimo 640x360 pixel del disegno: più lontano si vedrebbero zone dove i nemici
non esistono ancora. Quando la telecamera è più lontana del solito il terreno è
disegnato per un blocco in più su ogni lato. L'interfaccia non cambia dimensione.

Ciò che sta fermo è disegnato su pixel interi del disegno. Personaggi, proiettili
e telecamera si muovono invece di un pixel dello schermo alla volta, quattro
volte più piccolo: con passi interi la camminata andrebbe a scatti. La telecamera
raggiunge il giocatore con un leggero ritardo.

Il ritardo è solo della telecamera. Il proprio personaggio cammina, si gira e
inizia a lanciare appena si preme, anche online: vedi "Risposta immediata" in
[multiplayer.md](multiplayer.md). Si gira in circa 60 ms per mezzo giro, gli
altri in 175 ms.

La vista schiaccia il terreno a metà: a velocità costante, camminare in su o in giù
sembrerebbe lento la metà che camminare di lato. Per questo tutti i personaggi, a
piedi e in sella, percorrono più caselle in verticale (+33%) e meno in orizzontale
(-17%); lungo i lati delle caselle la velocità è quella della scheda. Sullo schermo il
verticale resta all'80% dell'orizzontale. Il valore è `UPRIGHT` in `world/iso.rs`.
Proiettili, spinte e scatti non cambiano.

L'ordine di disegno è: terreno, segnali a terra, personaggi e oggetti, effetti,
interfaccia. Personaggi e oggetti sono ordinati in base al punto in cui toccano
terra. Se un albero o una roccia copre il giocatore, diventa semitrasparente.

### Mappa

**Decisione dell'autore:** la mappa è generata dal codice, partendo da un numero
fisso.

*   **Dimensione:** 704x704 caselle. A 4 caselle al secondo servono circa 176
    secondi per andare da un lato all'altro in linea retta. Oltre il bordo la
    mappa continua fino a 1088x1088 caselle, vuote tranne l'isola delle battaglie
    e i piani dei dungeon: vedi [multiplayer.md](multiplayer.md) e
    [dungeon.md](dungeon.md).
*   **Zone:** quattro aree con colori, vegetazione e nemici propri: prato, bosco,
    rocce e terra bruciata vicino al drago. Servono a rendere riconoscibili
    luoghi creati con le stesse poche immagini.
*   **Partenza e arena:** si trovano su due lati opposti. Un sentiero le collega,
    altrimenti trovare il drago su una mappa così grande dipenderebbe dal caso.
    Attorno alla partenza c'è la città, una zona sicura di raggio 20 caselle
    descritta in [city.md](city.md). Il sentiero comincia dalla sua porta est.
*   **Vegetazione e rocce:** la zona ne decide quantità e varietà. Non compaiono
    mai su sentiero, partenza e arena, che restano quindi sempre raggiungibili.
*   **Nemici:** gruppi fuori dalla zona di partenza, più difficili avvicinandosi
    all'arena.

Il generatore di numeri casuali è scritto nel progetto. Un aggiornamento di una
libreria esterna non può quindi cambiare la mappa.

La mappa intera resta in memoria come dati compatti: due byte per casella, circa
1,5 MB. Le immagini vengono create solo nel blocco di 16x16 caselle in cui si trova
il giocatore e negli otto blocchi vicini, poi rimosse quando si allontana. Lo
stesso vale per i nemici piccoli: se il loro blocco esce dall'area attiva,
tornano al punto di partenza con la vita piena.

### Movimento e comandi

*   **Clic destro sul terreno:** muove il personaggio. Se il punto non è
    raggiungibile, va al più vicino raggiungibile. Tenuto premuto, il personaggio
    segue il mouse.
*   **Clic destro su un nemico:** lo seleziona, lo insegue e lo colpisce con l'arma
    finché cade o arriva un altro ordine.
*   **Clic sinistro su un personaggio:** lo seleziona, anche se è un'altra persona.
    Un secondo clic su un nemico lo attacca; nelle impostazioni può bastare il
    primo. Su terreno vuoto toglie la selezione.
*   **Spazio:** attacca il nemico selezionato, o quello più vicino al mouse.
*   **Q, W, E, R, D, F:** lanciano le spell, nel modo scelto nelle impostazioni.
    Il clic destro annulla la mira.
*   **A:** chiama la cavalcatura e sale in sella, o scende.
*   **S:** ferma il personaggio e annulla il lancio.
*   **I:** apre l'inventario.
*   **Esc:** chiude ciò che è aperto, altrimenti apre le impostazioni.
*   **Clic sinistro su cassa o sacchetta:** il personaggio si avvicina e la apre.
*   **Clic sinistro su un artigiano, un albero o un masso:** il personaggio si
    avvicina e apre il menu, o comincia a raccogliere.

**I giocatori camminano dritti**, sia verso un punto a terra sia verso un nemico,
una cassa o un albero:

*   davanti a un muro, o sul bordo di un'altura, si fermano;
*   se il muro è di traverso, fino a 45 gradi, ci scivolano lungo;
*   un ostacolo largo una casella, come un albero isolato, viene scansato.

**Nemici e drago trovano la strada da soli.** Il loro percorso si calcola sulla
griglia delle caselle con l'algoritmo A*, limitato a 32 caselle. Il risultato viene
poi raddrizzato, per evitare un movimento a scatti da una casella all'altra.

**Fluidità.** Nessun comando dato un po' in anticipo va perso:

*   una spell chiesta durante un altro lancio, o negli ultimi 0,45 secondi della
    sua ricarica, parte appena può;
*   il tasto destro tenuto premuto non interrompe mai un lancio, e la camminata
    riprende da sola quando finisce;
*   un nuovo clic interrompe il lancio solo se mancano più di 0,25 secondi,
    altrimenti aspetta.

**Modi di lancio.** Valgono per le spell da mirare:

| Modo | Comportamento |
|---|---|
| Al clic | Il tasto lancia subito nel punto del mouse, senza anteprima |
| Al rilascio (predefinito) | L'area si vede finché il tasto è premuto, lasciandolo la spell parte |
| Con conferma | Il tasto mostra l'area, il clic sinistro lancia |

Con la mira assistita, le spell su un bersaglio scelgono il nemico più vicino al
mouse, entro due caselle.

**Selezione.** In alto a sinistra ci sono volto, nome, vita e mana del giocatore e,
alla loro destra, quelli del personaggio selezionato, che ha anche un anello a
terra. La selezione serve solo a guardare: regole e server non la conoscono.
Finisce quando il personaggio cade o esce dalla vista.

### Impostazioni

Modo di lancio, mira assistita, numeri dei danni, schermo intero, scossa dello
schermo, volumi di effetti e musica, posto della finestra del gruppo. Sono
salvate in un piccolo file di testo nella cartella che ogni sistema riserva alle
impostazioni; su macOS è
`~/Library/Application Support/Drago di Cenere/settings.txt`. Mentre la finestra
è aperta il gioco è in pausa.

### Suoni

Non ci sono registrazioni: `tools/sounds`, un progetto separato senza librerie,
calcola ogni suono e scrive file WAV a 22050 Hz e un canale. Sono 35 effetti, il
vento delle quattro zone e due musiche, una per il viaggio e una per il drago.
In totale occupano circa 6 MB.

Il gioco li riproduce seguendo gli stessi eventi usati dal disegno. Il volume
cala con la distanza dal giocatore, fino a sparire a 15 caselle. I test e gli
esempi non caricano questa parte e restano muti.

### Spell

**Decisione dell'autore:** le spell sono dati scritti in Rust, non file esterni e
non codice dedicato per ogni spell.

Ogni spell è una definizione costante con questi campi:

*   nome, icona, ricarica, tempo di lancio, costo in mana e gittata;
*   tipo di bersaglio: se stessi, un'unità, un punto a terra o una direzione;
*   una sequenza di passi. Ogni passo ha un ritardo, una forma (unità singola,
    cerchio, cono o linea), una distanza dal punto mirato e un elenco di effetti.

Gli effetti vengono da un elenco fisso: danno, cura, applicazione di uno stato
(buff, debuff o stun) e cleanse. Ogni effetto indica se vale per gli ostili o
per gli alleati di chi lancia, che è alleato di se stesso. Gli attacchi complessi del drago si ottengono
con più passi in sequenza, senza codice riservato al drago. Un comportamento che
i passi non sanno esprimere richiede un nuovo effetto nell'elenco, disponibile
da quel momento per tutti.

Input del giocatore e intelligenza dei nemici producono la stessa richiesta di
lancio: chi lancia, quale spell e verso dove. Da lì in poi il percorso è unico.

```mermaid
flowchart LR
    A["Tastiera e mouse"] --> C["Richiesta di lancio"]
    B["Intelligenza di nemici e drago"] --> C
    C --> D["Controlli: ricarica, mana, gittata, stun"]
    D --> E["Esecuzione dei passi"]
    E --> F["Danno, cura, stati, cleanse"]
    G["Definizione della spell"] --> D
    G --> E
    G --> H["Anteprima e segnali a terra"]
```

L'anteprima del giocatore e i segnali a terra del drago leggono la forma dalla
definizione della spell. Mostrano quindi la stessa area che verrà colpita.

Lo stun impedisce di muoversi e lanciare spell, cleanse compreso.

Il costo di questa scelta è che ogni ritocco richiede di ricompilare. Per
limitarlo, durante lo sviluppo si usa l'opzione `dynamic_linking` di Bevy, che
riduce i tempi delle ricompilazioni. Le misure sono nella sezione
"Compilazione".

### Danni e stati

> Superato da [combattimento.md](combattimento.md), che descrive statistiche,
> difese, controllo, mana di tutti i personaggi e attacco automatico. Da qui
> restano valide le fazioni e la regola dei 10 secondi.

Ogni personaggio ha vita massima, potenza e velocità. L'equipaggiamento le
modifica. Il danno finale è:

```text
danno = valore della spell
        * potenza di chi lancia
        * (1 + somma dei modificatori ai danni inflitti)
        * (1 + somma dei modificatori ai danni subiti dal bersaglio)
```

*   Una riduzione dei danni è un modificatore negativo. Ognuna delle due somme
    resta tra -0,75 e +2, quindi nessuno diventa invulnerabile o viene ucciso da
    buff accumulati all'infinito.
*   Lo stesso stato applicato di nuovo rinnova la durata e non si somma. Stati
    diversi si sommano.
*   Il cleanse rimuove tutti i debuff e lascia i buff.
*   Dopo uno stun, il bersaglio è immune ad altri stun per 3 secondi. Senza
    questa regola, più nemici insieme possono bloccare il giocatore fino alla
    morte.

Ogni personaggio appartiene a una fazione: giocatore o nemici. Una spell colpisce
i bersagli ostili o alleati rispetto a chi la lancia. Per questo il soffio di
fuoco ferisce il giocatore quando lo usa il drago, e il drago quando lo usa il
giocatore. Nel gioco online i giocatori sono ostili tra loro, tranne gruppi e
squadre: vedi [multiplayer.md](multiplayer.md).

Chi ha dato o ricevuto un colpo negli ultimi 10 secondi è in combattimento: non
può cambiare spell né equipaggiamento. Fuori dal combattimento la vita torna da
sola, del 3% al secondo.

Contro i nemici i 10 secondi sono l'attesa più lunga: un giocatore esce subito dal
combattimento quando nessun nemico ce l'ha più con lui, perché sono tutti morti o
hanno rinunciato. Un avversario ancora vivo trattiene però il giocatore per 2
secondi dall'ultimo colpo scambiato con lui, anche se non lo ha come bersaglio né
in lista; chi è morto o sparito non trattiene nessuno. I 10 secondi restano interi
dopo un colpo dato o ricevuto da un altro giocatore, e finché è vivo un nemico che
sceglie a modo suo, come i boss dei dungeon. I danni nel tempo lasciati da un
nemico morto o sparito non rimettono un giocatore in combattimento.

I giocatori hanno 200 di mana. Torna sempre da sola: 3,5 al secondo in
combattimento, 12 fuori. È piena al risveglio, all'ingresso nel mondo e all'inizio
di una battaglia. Nemici e drago non hanno mana e lanciano gratis.

### Nemici e drago

I nemici piccoli inseguono il giocatore quando si avvicina e lanciano la prima
spell pronta e a gittata del loro elenco.

Il drago usa lo stesso meccanismo con due elenchi: uno sopra metà vita, uno più
aggressivo sotto. Se il giocatore esce dall'arena, il drago recupera tutta la
vita e non può essere colpito dall'esterno.

```mermaid
stateDiagram-v2
    [*] --> Vivo
    Vivo --> Morente: "vita a zero"
    Morente --> Morto: "fine animazione, la cassa si riempie e si apre"
    Morto --> Avviso: "55 secondi dalla morte"
    Avviso --> Vivo: "60 secondi dalla morte"
```

Negli ultimi 5 secondi un segnale a terra mostra dove ricomparirà il drago.
L'arena ha una seconda uscita vicino alla cassa, quindi chi si trova lì non resta
intrappolato.

### Oggetti, inventario e cassa

*   Come le spell, gli oggetti sono dati scritti in Rust: nome, icona, posto,
    statistiche e spell. Le armi hanno tre spell fisse. Gli altri pezzi hanno due
    spell, e la scelta si cambia dalla scheda dell'oggetto.
*   L'inventario ha 24 spazi più i sei posti equipaggiati. Si trascina tra
    inventario, posti equipaggiati e cassa. Un oggetto rilasciato in un punto non
    valido torna dov'era. Fuori dalla finestra, il gioco chiede se distruggerlo.
*   I materiali stanno in mucchi, fino a 99 pezzi per spazio.
*   Togliere o cambiare un pezzo non azzera la ricarica della sua spell.
    Altrimenti basterebbe scambiare due pezzi per lanciare senza attendere.
*   I nemici lasciano a terra un mucchietto di Gold, che si raccoglie passandoci
    accanto, e, se hanno oggetti, una sacchetta. Durano 3 minuti. Ciò che non entra
    nell'inventario resta nella sacchetta: vedi [loot.md](loot.md).
*   La cassa si chiude quando il drago ricompare. Se è già aperta, resta
    utilizzabile finché il giocatore non chiude la finestra. Alla nuova uccisione
    il contenuto viene sostituito.

### Grafica

**Decisione dell'autore:** pixel ben visibili e forme semplici, non un aspetto
realistico. Ogni materiale ha solo tre toni piatti (ombra, base e luce) e un
contorno scuro di un pixel, senza sfumature.

Uno strumento separato, `tools/atlas`, disegna tutto:

```mermaid
flowchart LR
    A["Mappe di pixel e pose"] --> C["Fotogrammi"]
    B["Immagine in art/source (facoltativa)"] --> D["Griglia, palette e taglio"]
    D --> C
    C --> E["Cinque immagini con tabella delle posizioni"]
    E --> F["Gioco"]
```

| Soggetto | Cella | Figura | Fotogrammi |
|---|---|---|---|
| Giocatore e tre nemici | 112x112 | alta circa 33 pixel | 49 per ciascuna delle 5 direzioni disegnate |
| Quattro armi | 112x112 | - | stessi fotogrammi del giocatore |
| Drago | 224x176 | alto circa 75 pixel | 55 per ciascuna delle 5 direzioni disegnate |
| Tre cavalcature, da sole e con il cavaliere | 176x144 | alta circa 52 pixel | 45 per ciascuna delle 5 direzioni disegnate |

I personaggi si vedono da otto lati: tre sono lo specchio di altri tre. Ogni
figura è composta da pezzi (testa, busto, mani, piedi, arma) disegnati alla
risoluzione finale e spostati in ogni posa. Le proporzioni quindi non cambiano
durante le animazioni.

Un'immagine salvata in `art/source` sostituisce il soggetto corrispondente senza
modificare il gioco. Misure, nomi e ordine dei fotogrammi sono in
`art/prompts.md`.

### Ordine di disegno

Chi è più in basso sullo schermo copre chi gli sta dietro. Bevy 0.20.1 riordina
uno sprite solo quando cambia l'immagine o il colore, non quando cambia soltanto
la posizione. Ogni sprite che si muove in profondità va quindi segnato come
modificato a ogni fotogramma, altrimenti resta ordinato com'era prima.

### Memoria durante il gioco

Tutta la grafica sta in cinque immagini larghe 2048 pixel e alte da 284 a 1768:
personaggi e armi, drago, ambiente, effetti e icone, cavalcature. In totale
occupano circa 37 MB. Bevy tiene solo la copia usata dalla scheda grafica, senza una seconda
copia per il codice.

`examples/benchmark.rs` attraversa tutta la mappa e poi affronta il drago con 18
nemici piccoli, a 1920x1080. Sul Mac M1, prima delle cavalcature, ha misurato:

| Misura | Risultato | Obiettivo |
|---|---|---|
| Media | 131 fotogrammi al secondo | 60 |
| 1% più lento | 74 fotogrammi al secondo | 60 |
| RAM alla fine | 203 MB, picco 233 MB | meno di 500 MB |

La prova non apre una finestra e non carica i suoni, che aggiungono circa 6 MB.

### Compilazione

Il gioco dipende solo da Bevy 0.20.1. Lo strumento che prepara la grafica è un
progetto separato, così le sue librerie non pesano sul gioco.

`Cargo.toml` disattiva le funzioni predefinite di Bevy e tiene solo 2D,
interfaccia, finestra, gestione del mouse sull'interfaccia e suoni WAV. Restano
fuori 3D, gamepad e supporto a Linux e browser.

```toml
[dependencies]
bevy = { version = "=0.20.1", default-features = false, features = [
    "std", "default_app", "multi_threaded", "bevy_winit", "default_font",
    "2d_bevy_render", "ui_bevy_render", "bevy_picking", "ui_picking",
    "bevy_audio", "wav",
] }

[features]
dev = ["bevy/dynamic_linking"]

[profile.dev]
opt-level = 1
debug = "line-tables-only"

[profile.dev.package."*"]
opt-level = 2
debug = false

[profile.release]
lto = "thin"
codegen-units = 4
strip = true
```

Il numero di compilazioni in parallelo non si può impostare in `Cargo.toml`. Sta
in `.cargo/config.toml`, con `jobs = 4`.

Questa configurazione è stata provata sul Mac M1 con un progetto minimo: una
finestra con un quadrato e un testo. Il progetto è stato compilato ma non
avviato.

| Compilazione | Tempo | Picco di RAM | Swap |
|---|---|---|---|
| Sviluppo, da zero | 20 min 47 s | 2,9 GB | 0 |
| Sviluppo, dopo aver cambiato un numero | 1-2 s | 0,3 GB | 0 |
| Versione finale, da zero | 15 min 43 s | 3,1 GB | 0 |

La cartella di compilazione occupa 1,7 GB per lo sviluppo e altri 1,7 GB per la
versione finale. Il programma finale pesa 54 MB, grafica esclusa.

Limiti di queste misure:

*   Le ricompilazioni saranno più lente con il gioco completo, perché il codice
    di prova è di poche righe.
*   La RAM è stata letta ogni mezzo secondo, quindi un picco più breve può essere
    sfuggito.
*   Non è incluso l'analizzatore di Rust dell'editor, che usa altra RAM e altro
    spazio su disco.

La compilazione da zero serve la prima volta, quando si aggiorna Bevy o quando si
cambia la configurazione. Aumentare `jobs` può abbreviarla, usando più RAM.

## Alternatives Considered

Per spell e mappa l'autore ha scelto tra tre opzioni senza indicare un motivo. Le
ragioni riportate sono gli svantaggi presentati al momento della scelta.

### Spell: file di dati esterni

*   **Pros**: Danni e tempi si cambiano a gioco aperto, senza ricompilare.
*   **Cons**: Gli errori nei file emergono solo all'avvio. Serve una libreria in
    più per leggerli.
*   **Reason for Rejection**: Rejected by author: con le spell in Rust il
    compilatore segnala molti errori prima dell'avvio. Il vantaggio dei file è
    ridotto dalle ricompilazioni di 1-2 secondi misurate sul progetto minimo.
*   **Quando riconsiderarla**: Se con il gioco completo ogni ritocco richiede più
    di 15 secondi. I campi della spell sono gli stessi, quindi si possono
    spostare su file senza cambiare il codice che le esegue.

### Spell: codice dedicato per ognuna

*   **Pros**: Libertà completa per gli attacchi più complessi del drago.
*   **Cons**: Codice ripetuto, e un'anteprima da scrivere per ogni spell, che può
    mostrare un'area diversa da quella colpita.
*   **Reason for Rejection**: Rejected by author: con oltre 20 spell, una modifica
    alle regole comuni può obbligare a ricontrollarle tutte.

### Mappa: disegnata a mano con Tiled

*   **Pros**: Controllo su ogni dettaglio e luoghi riconoscibili.
*   **Cons**: Il posizionamento di 704x704 caselle è lavoro manuale. Il plugin
    esterno può restare indietro quando esce una nuova versione di Bevy.
*   **Reason for Rejection**: Rejected by author: una mappa così grande resta in
    parte vuota senza molte ore di lavoro.

### Mappa: luoghi fissi e riempimento automatico

*   **Pros**: Percorso e arena studiati, vegetazione creata dal codice.
*   **Cons**: Ogni luogo si sposta modificando coordinate, senza vedere il
    risultato in un editor.
*   **Reason for Rejection**: Rejected by author: più regole da mantenere rispetto
    a una mappa tutta generata.
*   **Nota**: Il piano ne riprende una parte. Partenza, sentiero e arena seguono
    regole fisse, perché altrimenti il drago sarebbe difficile da trovare.

### Prospettiva: vista a 3/4 di Drakantos

*   **Pros**: Mappa, collisioni e anteprime più semplici. Gli screenshot di
    Drakantos sarebbero un riferimento diretto anche per edifici e terreno.
*   **Cons**: Perde la diagonale tipica di Albion Online.
*   **Reason for Rejection**: Rejected by author: la prospettiva deve essere
    quella di Albion Online.

### Bevy con tutte le funzioni predefinite

*   **Pros**: Una sola riga in `Cargo.toml`, senza elenco di funzioni da
    mantenere.
*   **Cons**: Compila anche 3D, audio e gamepad, che il gioco non usa.
*   **Reason for Rejection**: Contrasta con l'obiettivo di limitare la memoria. La
    differenza non è stata misurata.

### Attacco automatico come in Albion Online

*   **Pros**: Riempie i tempi tra una spell e l'altra e permette di colpire anche
    con tutte le spell in ricarica.
*   **Cons**: Aggiunge una seconda forma di attacco, con regole e animazioni
    proprie, oltre alle spell.
*   **Reason for Rejection**: Nella prima versione la spell Q, con ricarica breve,
    svolge quel ruolo. Va riconsiderato se le prove mostrano pause troppo lunghe
    nel combattimento.

### Additional Resources

*   [Drakantos su Steam](https://store.steampowered.com/app/2454980): riferimento
    di stile.
*   [Funzioni Cargo di Bevy](https://docs.rs/crate/bevy/0.20.1/source/docs/cargo_features.md)

### Future Improvements

*   **Qualità casuale degli oggetti**: ogni pezzo trovato avrebbe statistiche un
    po' diverse. Darebbe un motivo per uccidere il drago più volte, che nella
    prima versione resta debole.
*   **Attacco automatico e salvataggi**: esclusi dalla prima versione.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

I percorsi partono dalla cartella principale di un nuovo repository. Il nome del
programma è provvisorio: `drago`.

### Contenuti della prima versione

> I valori di oggi sono in [combattimento.md](combattimento.md), "Valori di
> partenza". Quelli qui sotto sono della prima versione.

I valori sono un punto di partenza da bilanciare giocando. L'obiettivo è uno
scontro con il drago di 2-4 minuti. In una simulazione che lancia ogni spell
appena è pronta e non sbaglia mai, il drago cade in 135 secondi con l'arco, 152
con la spada, 156 con il bastone e 147 con la lancia e le piastre. Una persona
che schiva impiega di più. Chi non schiva mai muore in 24-30 secondi.

Distanze in caselle, tempi in secondi. "Potenza" moltiplica danni e cure.

**Spell delle armi**

| Arma | Tasto | Spell | Bersaglio e forma | Effetto | Ricarica |
|---|---|---|---|---|---|
| Spada | Q | Fendente | Direzione, cono 90°, lungo 2,5 | 37 danni | 1,2 |
| Spada | W | Colpo stordente | Unità ostile entro 2,5 | 80 danni, stun 1,5 | 10 |
| Spada | E | Turbine | Se stessi, cerchio raggio 3 | 5 passi ogni 0,4: 70 danni | 25 |
| Arco | Q | Freccia | Unità ostile entro 8 | 34 danni | 1,2 |
| Arco | W | Pioggia di frecce | Punto entro 8, cerchio raggio 2,5 | 3 passi ogni 0,5: 45 danni | 9 |
| Arco | E | Freccia perforante | Direzione, linea 10x1 | 280 danni, danni subiti +20% per 5 | 25 |
| Bastone sacro | Q | Luce | Unità ostile entro 7 | 46 danni | 1,2 |
| Bastone sacro | W | Cura | Se stessi; per lo sciamano un compagno entro 7 | cura 200 | 10 |
| Bastone sacro | E | Cerchio sacro | Punto entro 6, cerchio raggio 3 | 5 passi ogni 1: 70 danni agli ostili, cura 60 agli alleati | 30 |
| Lancia del drago | Q | Artiglio | Direzione, cono 60°, lungo 3 | 54 danni | 1,6 |
| Lancia del drago | W | Scaglie | Se stessi | danni subiti -30% per 5 | 14 |
| Lancia del drago | E | Soffio di fuoco | Direzione, cono 60°, lungo 8 | 4 passi ogni 0,4: 90 danni, danni subiti +10% per 6 | 25 |

**Spell degli altri pezzi.** Agiscono tutte su chi le lancia, tranne Campo di
gelo. I due oggetti dello stesso posto offrono le stesse due spell e differiscono
nelle statistiche.

| Posto | Tasto | Prima spell | Seconda spell |
|---|---|---|---|
| Elmetto | R | Purificazione: cleanse, ricarica 20 | Grido di guerra: danni inflitti +25% per 6, ricarica 25 |
| Armatura | D | Pelle di pietra: danni subiti -40% per 4, ricarica 25 | Rigenerazione: 5 passi ogni 1, cura 50, ricarica 25 |
| Scarpe | F | Scatto: velocità +60% per 3, ricarica 15 | Campo di gelo: cerchio raggio 3, velocità degli ostili -40% per 3, ricarica 18 |

**Spell esclusive di nemici e drago**

| Spell | Bersaglio e forma | Effetto | Ricarica |
|---|---|---|---|
| Maledizione | Unità ostile entro 6 | 40 danni, danni subiti +20% per 5 | 6 |
| Colpo di coda | Se stessi, cerchio raggio 4, ritardo 0,8 | 150 danni, stun 1 | 12 |
| Pioggia di meteore | Punto entro 12, cinque cerchi raggio 2 a distanze diverse | 1 passo ogni 0,4: 120 danni | 18 |
| Ruggito | Se stessi, cerchio raggio 10 | danni subiti dagli ostili +25% per 6 | 20 |

Tempo di lancio:

*   **Istantanee:** Scaglie e tutte le spell di elmetto, armatura e scarpe.
    Partono anche durante un altro lancio e non fermano la camminata.
*   **0,2:** Fendente, Freccia e Luce. Artiglio 0,3.
*   **0,5:** Colpo di coda e Ruggito, che devono vedersi arrivare.
*   **1:** Soffio di fuoco e Pioggia di meteore.
*   **0,35:** le altre.

Un nuovo ordine di movimento annulla il lancio senza avviare la ricarica. Uno
stun lo interrompe, avvia la ricarica e fa pagare la mana.

Costo in mana:

*   **0:** le quattro spell Q.
*   **10:** Scatto.
*   **15:** Colpo stordente, Pioggia di frecce e Scaglie.
*   **20:** Cura, Purificazione, Grido di guerra, Pelle di pietra e Campo di gelo.
*   **25:** Rigenerazione.
*   **35:** Turbine e Freccia perforante.
*   **40:** Cerchio sacro e Soffio di fuoco.

**Personaggi**

| Personaggio | Vita | Potenza | Velocità | Spell |
|---|---|---|---|---|
| Giocatore, senza equipaggiamento | 1000 | 1,0 | 4 | dall'equipaggiamento |
| Goblin (prato) | 250 | 0,6 | 3,2 | Fendente, Colpo stordente |
| Arciere scheletro (bosco) | 220 | 0,6 | 3 | Freccia |
| Sciamano (rocce) | 300 | 0,6 | 2,8 | Maledizione, Cura |
| Drago | 10000 | 1,2 | 2,5 | elenchi qui sotto |

Nella terra bruciata compaiono tutti e tre i nemici piccoli insieme.

*   **Drago sopra metà vita:** Soffio di fuoco, Colpo di coda, Artiglio.
*   **Drago sotto metà vita:** Pioggia di meteore, Ruggito, Soffio di fuoco,
    Colpo di coda, Artiglio.

Tra una spell e l'altra il drago aspetta 1,5 secondi. Soffio di fuoco e Artiglio
sono le stesse definizioni usate dalla Lancia del drago.

**Equipaggiamento**

| Oggetto | Statistiche | Dove si trova |
|---|---|---|
| Elmo di cuoio / di piastre | vita +50, potenza +5% / vita +150 | inizio / nemici |
| Giacca di cuoio / corazza di piastre | vita +100, potenza +10% / vita +300 | inizio / nemici |
| Stivali di cuoio / di piastre | vita +30, velocità +10% / vita +100 | inizio / nemici |
| Spada, Arco, Bastone sacro | nessuna | inventario iniziale, spada equipaggiata |
| Lancia del drago | potenza +25% | si crea, con 5 scaglie della cassa |
| Cavallo | in sella: velocità +70%, vita 300 | inizio |
| Lupo di brina | in sella: velocità +100%, vita 150 | nemici |
| Cucciolo di Vharok | in sella: velocità +50%, vita 500, tre spell | cassa |

La scheda di ogni nemico dice quanti Gold lascia e quali oggetti. Per ora tutti i
piccoli lasciano un pezzo di piastre casuale nel 15% dei casi e, a parte, il lupo
nell'1%. La cassa contiene sempre 5 scaglie di drago e due pezzi casuali tra
i nove di cuoio, di piastre e di stoffa. Nel 10% dei casi c'è anche il cucciolo. Con
le scaglie si crea la Lancia del drago: vedi [city.md](city.md).

### Ordine di lavoro

Ogni fase si chiude quando il criterio indicato è soddisfatto.

1.  **Prova grafica.** Un albero, una casella e una camminata disegnati dallo
    strumento. *Criterio:* l'autore approva l'aspetto.
2.  **Mondo e movimento.** Mappa, blocchi, telecamera e percorsi, con forme
    colorate. *Criterio:* si va dalla partenza all'arena con il mouse.
3.  **Combattimento.** Spell, stati, anteprima e un nemico. *Criterio:* CUJ 1 e
    CUJ 3.
4.  **Oggetti e interfaccia.** Inventario, equipaggiamento, scheda e barra delle
    spell. *Criterio:* cambiare arma cambia Q, W ed E.
5.  **Drago e cassa.** *Criterio:* CUJ 2 e CUJ 4.
6.  **Grafica completa.** Tutte le immagini sostituiscono le forme colorate.
7.  **Misure e bilanciamento.** *Criterio:* i limiti misurabili degli obiettivi
    sono rispettati.

La prima fase non dipende dalle altre e può procedere insieme alla seconda.

### Target Files to Create/Modify

Tutti i file sono da creare.

#### Progetto

| File | Contenuto | Perché |
|---|---|---|
| `Cargo.toml` | Configurazione della sezione "Compilazione". Esclude `tools/atlas` dal progetto principale | Limita ciò che viene compilato |
| `Cargo.lock` | Versioni esatte, generate da Cargo | Compilazioni ripetibili |
| `rust-toolchain.toml` | Rust 1.98.1 | Versione con cui sono state fatte le misure |
| `.cargo/config.toml` | `jobs = 4` | Limita la RAM usata per compilare |
| `.gitignore` | `target/` e `tools/atlas/target/` | Evita di salvare gigabyte di file generati |
| `README.md` | Comandi per avviare e provare il gioco, tasti, preparazione della grafica | Punto di ingresso al progetto |

#### Avvio e valori comuni

| File | Contenuto | Perché |
|---|---|---|
| `src/main.rs` | Finestra 1280x720 ridimensionabile e avvio | Contiene solo ciò che richiede una finestra |
| `src/lib.rs` | Elenco dei moduli. Un gruppo per le regole e uno per disegno e interfaccia | I test usano solo le regole |
| `src/config.rs` | Dimensioni della mappa, velocità, tempi della ricomparsa, numero fisso della mappa | Un solo punto per i valori generali |
| `src/state.rs` | Stati del gioco: schermata iniziale e partita | Play avvia la partita. La morte è una condizione del giocatore: il mondo continua, e dopo 3 secondi rinasce alla partenza |

#### Mondo

| File | Contenuto | Perché |
|---|---|---|
| `src/world/mod.rs` | Collega le parti del mondo | Ingresso del modulo |
| `src/world/iso.rs` | Conversioni tra terreno e schermo, ordine di disegno | Usate da mouse, disegno e anteprime |
| `src/world/random.rs` | Generatore di numeri casuali e rumore per le zone | La mappa non dipende da librerie esterne |
| `src/world/generate.rs` | Zone, partenza, sentiero, arena con due uscite, vegetazione, gruppi di nemici | Costruisce la mappa all'avvio |
| `src/world/grid.rs` | Dati compatti delle caselle: zona, oggetto, percorribilità | Mappa intera in circa 1 MB |
| `src/world/chunks.rs` | Crea e rimuove i blocchi 16x16 attorno al giocatore | Limita ciò che è attivo |
| `src/world/pathfinding.rs` | A* entro 32 caselle, raddrizzamento, punto raggiungibile più vicino | Movimento attorno agli ostacoli |

#### Combattimento

| File | Contenuto | Perché |
|---|---|---|
| `src/combat/mod.rs` | Ordine delle operazioni: richieste, passi, effetti, morti | Risultato uguale a ogni esecuzione |
| `src/combat/definition.rs` | Struttura di spell, passi, forme ed effetti | Linguaggio comune a tutte le spell |
| `src/combat/spells.rs` | Le 22 spell delle tabelle | Unico file da modificare per ritoccarle |
| `src/combat/cast.rs` | Richiesta di lancio, controlli, tempo di lancio, ricarica, passi | Percorso unico per giocatore, nemici e drago |
| `src/combat/shapes.rs` | Chi si trova in unità, cerchio, cono o linea | Usato sia dai danni sia dalle anteprime |
| `src/combat/status.rs` | Buff, debuff, stun, immunità, durata, cleanse | Regole degli stati |
| `src/combat/damage.rs` | Formula dei danni, cure, vita e morte | Una sola formula per tutti |

#### Personaggi

| File | Contenuto | Perché |
|---|---|---|
| `src/actors/mod.rs` | Vita, potenza, velocità, fazione, direzione dello sguardo | Dati comuni a tutti i personaggi |
| `src/actors/movement.rs` | Segue il percorso, applica rallentamenti e stun | Stesso movimento per tutti |
| `src/actors/player.rs` | Creazione, equipaggiamento iniziale, morte e rinascita | Regole del solo giocatore |
| `src/actors/ai.rs` | Scelta della spell e distanza da tenere | Usato sia dai nemici piccoli sia dal drago |
| `src/actors/enemies.rs` | Tre nemici, inseguimento, scelta della spell, ritorno al posto | Nemici piccoli |
| `src/actors/dragon.rs` | Stati, due elenchi di spell, limite dell'arena, ricomparsa | Regole del drago, senza spell proprie nel codice |

#### Oggetti

| File | Contenuto | Perché |
|---|---|---|
| `src/items/mod.rs` | Tipi di oggetto e posti equipaggiabili | Ingresso del modulo |
| `src/items/catalog.rs` | I 10 oggetti della tabella | Unico file da modificare per ritoccarli |
| `src/items/inventory.rs` | 24 spazi, equipaggiamento, scelta della spell, ricariche conservate | Regole provabili senza interfaccia |
| `src/items/chest.rs` | Apertura, riempimento e chiusura della cassa | Segue gli stati del drago |
| `src/items/drops.rs` | Ciò che lascia un nemico, dalla sua scheda | Ricompense dei nemici |
| `src/items/sack.rs` | Sacchette a terra | Vedi [loot.md](loot.md) |
| `src/items/pile.rs` | Mucchietti di Gold e raccolta | Vedi [loot.md](loot.md) |

#### Comandi, disegno e interfaccia

| File | Contenuto | Perché |
|---|---|---|
| `src/input.rs` | Trasforma clic e tasti in ordini di movimento e richieste di lancio | Il resto del gioco non conosce i tasti |
| `src/settings.rs` | Scelte di chi gioca, lette e salvate in un file di testo | Restano tra una partita e l'altra |
| `src/audio.rs` | Quale suono parte a ogni evento, volume, musica | I suoni non toccano le regole |
| `src/render/mod.rs` | Telecamera con ingrandimento intero, scossa, moduli grafici | Pixel tutti della stessa dimensione |
| `src/render/atlas.rs` | Carica le cinque immagini, tenendo solo la copia per la scheda grafica | Limita la RAM |
| `src/render/frames.rs` | Posizione di ogni fotogramma. Generato da `tools/atlas` | Evita una libreria per leggere file di dati |
| `src/render/sprites.rs` | Animazioni, specchiatura, arma visibile, barre della vita | Aspetto dei personaggi |
| `src/render/ground.rs` | Terreno, vegetazione, alberi semitrasparenti davanti al giocatore | Aspetto della mappa |
| `src/render/signals.rs` | Anteprima delle spell e segnali a terra | Usa le forme di `shapes.rs` |
| `src/render/effects.rs` | Effetti delle spell, simboli degli stati, numeri dei danni | Rende leggibile il combattimento |
| `src/ui/mod.rs` | Colori e parti comuni dell'interfaccia | Aspetto uniforme |
| `src/ui/menu.rs` | Schermata iniziale con Play e Impostazioni | CUJ 1 |
| `src/ui/settings.rs` | Finestra delle impostazioni | Modi di lancio, volumi, schermo |
| `src/ui/hud.rs` | Vita, spell con ricarica, stati attivi, barra del drago | Informazioni durante il combattimento |
| `src/ui/inventory.rs` | Inventario, cassa, trascinamento, scheda e scelta della spell | CUJ 2 |

#### Grafica

| File | Contenuto | Perché |
|---|---|---|
| `art/prompts.md` | Stile, misure delle celle e ordine dei fotogrammi | Permette di ridisegnare con lo stesso stile |
| `art/palette.png` | Palette comune, 36 scale da 3 toni | Uniforma le immagini |
| `art/source/*.png` | Immagini che sostituiscono un soggetto. Per ora nessuna | Permette di ridisegnare a mano |
| `assets/fonts/` | Carattere Jersey 10 e la sua licenza OFL | Testo in stile pixel, con le lettere accentate |
| `assets/atlas/characters.png` | Personaggi e armi | Letta dal gioco |
| `assets/atlas/dragon.png` | Drago | Letta dal gioco |
| `assets/atlas/environment.png` | Terreno, alberi, rocce, piante, cassa | Letta dal gioco |
| `assets/atlas/effects.png` | Effetti, icone e interfaccia | Letta dal gioco |
| `tools/atlas/Cargo.toml`, `tools/atlas/Cargo.lock` | Progetto separato con la sola libreria `image` | Non pesa sulla compilazione del gioco |
| `tools/atlas/src/main.rs` | Elenco dei soggetti, composizione, scrittura di `frames.rs` | Crea le immagini lette dal gioco |
| `tools/atlas/src/convert.rs` | Riduzione alla griglia, palette, taglio | Prepara le immagini di `art/source` |
| `tools/atlas/src/paint.rs`, `palette.rs` | Pennelli a pixel interi, mappe di pixel, contorni, colori | Parte comune a tutti i soggetti |
| `tools/atlas/src/characters.rs`, `dragon.rs`, `scenery.rs`, `effects.rs`, `icons.rs` | I soggetti disegnati dal codice | Tutta la grafica del gioco |
| `tools/atlas/contact.py` | Fogli di prova ingranditi, con le pose affiancate | Controllare i disegni senza avviare il gioco |

#### Suoni

| File | Contenuto | Perché |
|---|---|---|
| `assets/sounds/*.wav` | I 41 suoni | Letti dal gioco |
| `tools/sounds/src/main.rs` | Elenco dei suoni e scrittura dei file WAV | Unico punto da cui si rigenerano |
| `tools/sounds/src/synth.rs` | Onde, rumore, filtri ed eco | Parte comune a tutti i suoni |
| `tools/sounds/src/effects.rs`, `ambience.rs`, `music.rs` | Effetti, vento delle zone, le due musiche | I suoni veri e propri |

#### Test

| File | Contenuto | Perché |
|---|---|---|
| `tests/spells.rs` | Il drago e il giocatore lanciano lo stesso Soffio di fuoco: stessa area, danni in proporzione alla potenza | Requisito centrale dell'autore |
| `tests/status.rs` | Riduzione e aumento dei danni, limiti, durata rinnovata, cleanse, stun e immunità | CUJ 3 |
| `tests/world.rs` | Stessa mappa a ogni avvio, arena raggiungibile da entrambe le uscite, sentiero libero | La mappa non viene controllata a mano |
| `tests/inventory.rs` | Trascinamento non valido, inventario pieno, ricarica conservata al cambio | Evita oggetti persi o duplicati |
| `tests/dragon.rs` | Cassa chiusa con il drago vivo, avviso a 55 secondi, ricomparsa a 60, vita piena se il giocatore muore o esce | CUJ 2 e CUJ 4 |
| `tests/interface.rs` | Play, camminata, mira, trascinamento, scelta della spell e cassa, con eventi di mouse e tastiera | Prova l'intero gioco, disegno compreso, senza finestra |
| `examples/snapshot.rs` | Foto di 28 scene preparate | Controllare l'aspetto dopo una modifica |
| `examples/trailer.rs` | Video di sette scene, giocate con mouse e tastiera simulati | Mostrare il gioco, e rifare il video dopo una modifica |
| `examples/benchmark.rs` | Fotogrammi al secondo e RAM nel caso peggiore | Verifica dei limiti misurabili |

### Verification Plan

*   **Compilazione:** `cargo build --features dev` per lo sviluppo,
    `cargo build --release` per la versione finale.
*   **Test:** `cargo test --workspace --features dev`. Non aprono finestre. Tutti
    usano solo le regole di gioco, tranne quello dell'interfaccia.
*   **Controlli del codice:** `cargo fmt --check` e
    `cargo clippy --workspace --all-targets --features dev -- -D warnings`.
*   **Prova manuale:** i quattro CUJ, giocati per intero a ogni fase che li
    riguarda.
*   **RAM:** lettura con `footprint` sulla versione finale, dopo aver attraversato
    la mappa e combattuto il drago. Limite 500 MB.
*   **Fotogrammi:** diagnostica di Bevy, con il drago e 20 nemici attivi. Limite
    60 al secondo.
*   **Ricompilazione:** tempo dopo aver cambiato un valore in
    `src/combat/spells.rs`. Oltre 15 secondi si riconsiderano i file di dati.
