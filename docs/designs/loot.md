# Loot: sacchette, full loot e bottino dei nemici

*   **Author:** Alessandro Bruno
*   **Status:** Approved
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Un mostro può mettere un giocatore KO, ma non gli fa perdere nulla.
Fuori dalla città e dalle battaglie, chi viene ucciso da un altro giocatore
lascia a terra una **sacchetta** con tutti i suoi
oggetti. Chiunque può aprirla e prenderli. Anche i nemici lasciano ciò che dice la
loro scheda: gli oggetti in una sacchetta e i Gold in un **mucchietto**, che va al
primo che ci passa accanto.

Sacchette e mucchietti restano a terra 3 minuti, poi spariscono con ciò che
contengono.

I Gold sono la valuta descritta nel documento del [mercato](mercato.md).
I nemici diventano il modo in cui ne entrano di nuovi nel gioco.

## The Problem

1.  **Morire non costa niente.** Oggi si torna alla partenza dopo 3 secondi con
    tutti gli oggetti. Uno scontro tra giocatori non ha una posta in gioco.
2.  **Gli oggetti non escono mai dal gioco.** Una volta creata, una spada dura per
    sempre. Dopo un po' tutti hanno tutto, e raccolta, creazione e mercato non
    servono più.
3.  **Il bottino dei nemici è uguale per tutti.** Ogni nemico piccolo ha il 15% di
    probabilità di lasciare un elmo, un'armatura o un paio di scarpe. Il valore è scritto nel codice e
    non dipende da chi si è sconfitto.
4.  **Mancano i Gold.** Senza qualcosa che ne crei, le fee del mercato li
    consumerebbero.

### Rischi da tenere presenti

*   **Ricominciare da niente.** Senza arma non si hanno spell. Chi perde tutto deve
    poter riprendere a giocare subito, altrimenti smette.
*   **Chi è più forte diventa più forte.** Chi vince prende anche l'equipaggiamento
    di chi ha perso. I nuovi arrivati sono il bersaglio più facile, e la strada
    fuori dalla città è un buon punto per aspettarli.
*   **Tre minuti bastano appena per tornare.** Dalla partenza all'arena del drago
    servono almeno 2 minuti e mezzo in linea retta, e il sentiero è più lungo. Chi
    muore lontano di solito non recupera niente.
*   **Il mercato può diventare una cassaforte.** Gli oggetti in vendita e quelli nei
    Ritiri non si perdono morendo. Lo limitano la fee per mettere un ordine, la scadenza
    e il numero massimo di posti, decisi nel documento del mercato.
*   **Troppi Gold.** I nemici ne creano ogni volta che muoiono. Se le fee ne tolgono
    meno, i prezzi salgono senza fine.

## Goals

### Morte di un giocatore

*   Se il colpo decisivo viene da un mostro, boss compresi, il giocatore va **KO**.
    Anche se ha appena combattuto contro altri giocatori, non lascia una sacchetta.
    Se nessuno lo finisce, si rialza sul posto con tutto quello che aveva.
*   Se un altro giocatore lo uccide direttamente o completa l'esecuzione durante
    il KO, perde **tutti gli oggetti**: borsa, equipaggiamento e attrezzo.
*   **Conserva i Gold.**
*   Si perdono anche le **cavalcature**. Il cavallo si ricompra in città da un NPC, lo
    stalliere, a un prezzo fisso di 200 Gold. Lupo di brina e Cucciolo di Vharok si
    ottengono di nuovo come oggi, dai nemici e dalla cassa del drago.
*   Gli oggetti restano gli stessi esemplari: numero, creatore e spell scelte non
    cambiano passando di mano.
*   Chi muore torna alla partenza quando preme **Rinasci**. Se non ha un'arma, riceve una
    **Spada di legno**: debole, non si può vendere e non finisce nella sacchetta.
*   Chi muore senza niente da lasciare non crea una sacchetta.
*   Chi si scollega in combattimento resta nel mondo per 20 secondi, come oggi. Se
    va KO, resta nel mondo fino al rialzo o all'esecuzione. Solo la morte fa perdere gli oggetti.

### Dove non vale

*   **In città** non si muore, perché è una zona sicura.
*   **Nelle battaglie sull'isola** non si perde niente. Si muore e si rientra più
    volte nella stessa partita: con il full loot si combatterebbe senza armi dopo la
    prima morte.

### Sacchetta

*   Compare dove è morto chi la lascia e porta il suo nome.
*   La può aprire chiunque sia vicino, anche il proprietario che torna indietro. Più
    persone possono averla aperta insieme: ogni oggetto va a chi lo prende per primo,
    e gli altri lo vedono sparire subito.
*   Resta 3 minuti. Scaduto il tempo, ciò che contiene è perso per sempre. Quando è
    vuota sparisce subito.
*   Il tempo passa anche se nessuno è nelle vicinanze, ma non mentre il server è
    spento. Dopo un riavvio la sacchetta è ancora al suo posto con il tempo che le
    restava.
*   Si può solo prendere. Non si possono mettere oggetti dentro una sacchetta.
*   Nella sacchetta ci sono solo oggetti. Senza oggetti non compare: i Gold di un
    nemico stanno nel [mucchietto](#mucchietto-di-gold).

### Mucchietto di Gold

*   Compare dove muore il nemico: piccolo, medio o grande secondo la quantità. Passando
    il mouse si legge quanti Gold sono. Non si clicca e non intralcia i clic sul
    terreno, sui nemici o sulle sacchette.
*   Lo raccoglie da solo il primo giocatore vivo (non morto e non KO), a piedi o a
    cavallo, che si trova nella sua casella o in una di quelle attorno: un quadrato di
    3 x 3. Non attraverso un muro o un dislivello.
*   Se nello stesso istante arrivano in più, lo prende il più vicino.
*   Va tutto **a chi lo raccoglie**: non si divide con il gruppo. Sopra di lui sale la
    scritta con i Gold presi, che vede solo lui, con il suono delle monete.
*   Si può raccogliere solo mezzo secondo dopo la caduta, così chi combatte da vicino
    fa in tempo a vederlo.
*   I mucchietti non si uniscono e non si nascondono sotto una sacchetta o un altro
    mucchietto.
*   Dura come una sacchetta: 3 minuti. I Gold che nessuno raccoglie contano come tolti
    dal gioco.
*   I giocatori conservano i Gold morendo: non lasciano mai mucchietti.

### Finestra della sacchetta

*   Si apre al centro dello schermo cliccando la sacchetta. Mostra gli oggetti in
    una griglia che scorre, come quella dell'inventario, che si apre accanto.
*   In alto ci sono il nome di chi l'ha lasciata e il tempo rimasto, che scende.
*   Un oggetto si prende trascinandolo nella borsa, con il clic destro o con Maiusc + clic.
    Il pulsante
    **Prendi tutto** prende ciò che ci sta.
*   Passando il mouse su un oggetto se ne legge la scheda.
*   Con la borsa piena un avviso lo dice, e ciò che non entra resta nella sacchetta.
*   Si può usare durante un combattimento. Indossare quello che si è preso no, come
    già accade oggi.
*   Allontanandosi la finestra si chiude.

### Bottino dei nemici

*   La scheda di ogni nemico dice quanti Gold lascia, da un minimo a un massimo, e
    quali oggetti può lasciare, ognuno con la propria probabilità e quantità. Si
    scrive in `#[enemy]`, accanto a vita e spell.
*   Ogni oggetto si estrae per conto suo: un nemico può lasciarne più di uno o
    nessuno.
*   Gli oggetti finiscono in una sacchetta, i Gold in un mucchietto accanto. Vale per
    tutti i nemici: piccoli, boss dei dungeon e drago. I Gold raccolti vanno
    direttamente al personaggio e non occupano posti.
*   Il bottino è **di chiunque arrivi per primo**, anche se non ha combattuto. Le
    sacchette dei nemici e quelle dei giocatori seguono la stessa regola.
*   Anche in un gruppo i Gold vanno tutti **a chi li raccoglie**. Non si dividono tra i
    compagni.
*   Un nemico senza campo `loot` non lascia niente. Una probabilità sbagliata, un
    minimo più alto del massimo o un oggetto inesistente non compilano.
*   Le sacchette sostituiscono gli oggetti sparsi a terra di oggi.

### Fama

*   Ogni nemico che lascia Gold vale anche una quantità fissa di Fama: 100 un goblin,
    5.000 un boss, 20.000 il drago. La Fama non si raccoglie, non si perde e non si dà a
    nessuno. Parte da 0 e per ora serve solo ad accumularla.
*   La prende chi ha combattuto quel nemico, chi ha curato chi lo combatteva, e i
    compagni di gruppo di questi. Tutti devono essere vivi ed entro 30 caselle, meno di
    quante separano due piani di un dungeon.
*   Si divide in parti uguali, arrotondate per difetto e mai sotto 1. Due gruppi sullo
    stesso nemico si dividono la stessa somma.
*   Il bonus di un buff vale solo per la parte di chi lo ha, e non toglie niente agli
    altri.
*   I nemici chiamati da un boss o con `/spawn` non ne danno.
*   L'**Elisir della Fama** dà il 50% in più per un'ora di gioco. Lo regala Oreste, l'artigiano
    delle prove. Usarne un altro riporta il tempo a un'ora: i bonus non si sommano.

### Limiti misurabili

*   Un oggetto non esiste mai due volte e non sparisce prima della scadenza. Una
    prova ferma il server tra la morte e il saccheggio, e mentre due persone prendono
    lo stesso oggetto.
*   Con 200 sacchette nel mondo e 20 persone che combattono, il 99% dei passi del
    server dura meno di 8 millisecondi.
*   Chi rinasce senza niente riesce a sconfiggere un goblin con la sola Spada di
    legno.

## Non-Goals

*   **Perdere i Gold morendo.** Scelta dell'autore.
*   **Tenere gli oggetti al sicuro.** Lo fa il [Deposito](deposito.md), una
    cassa in città con un documento proprio.
*   **Reputazione, taglie o punizioni** per chi uccide altri giocatori.
*   **Zone a rischio parziale.** Fuori dalla città il full loot vale ovunque.
*   **Oggetti che si rompono o si perdono in parte** alla morte.
*   **Buttare oggetti a terra** o lasciarli apposta per un amico.
*   **Contenuto della cassa del drago.** Resta quello deciso nel documento della
    città.

## Open Questions

Nessuna.

## Critical User Journeys (CUJs)

### CUJ 1: Uccidere un altro giocatore

*   **Given**: Due persone si affrontano fuori dalla città. Luca indossa cinque
    oggetti e ne ha dodici nella borsa.
*   **When**: Luca muore e l'altra persona clicca la sacchetta.
*   **Then**: Al centro dello schermo compaiono i 17 oggetti, il nome di Luca e il
    tempo rimasto. Quelli presi passano nella borsa di chi ha vinto, con il creatore
    originale.

### CUJ 2: Ripartire dopo aver perso tutto

*   **Given**: Luca ha 800 Gold e ha appena perso ogni oggetto.
*   **When**: Rinasce in città.
*   **Then**: Ha ancora 800 Gold e una Spada di legno in mano. Può comprare
    equipaggiamento al mercato o uscire a combattere un goblin.

### CUJ 3: Tornare a riprendere i propri oggetti

*   **Given**: Un goblin mette Luca KO a un minuto di strada dalla città. Un altro
    giocatore lo finisce. La sacchetta compare solo al termine dell'esecuzione.
*   **When**: Torna sul posto entro 3 minuti.
*   **Then**: Se nessuno è passato, la sacchetta contiene ancora tutto. Se qualcuno
    ha preso la spada, trova il resto.

### CUJ 4: Due persone sulla stessa sacchetta

*   **Given**: Due persone hanno aperto la stessa sacchetta.
*   **When**: Prendono lo stesso elmo nello stesso istante.
*   **Then**: Lo riceve una sola. All'altra l'elmo sparisce dalla finestra e un
    avviso dice che è già stato preso.

### CUJ 5: Bottino di un nemico

*   **Given**: La scheda del goblin dice da 5 a 10 Gold e il 10% di probabilità per
    un elmo.
*   **When**: Una persona sconfigge un goblin.
*   **Then**: Cade un mucchietto da 5 a 10 Gold, che raccoglie passandoci accanto. Circa
    una volta su dieci c'è anche una sacchetta con l'elmo.

### CUJ 6: La borsa è piena

*   **Given**: Una persona ha un solo posto libero e apre una sacchetta con quattro
    oggetti.
*   **When**: Preme **Prendi tutto**.
*   **Then**: Riceve un oggetto. Gli altri tre restano nella sacchetta, e un avviso
    dice che la borsa è piena.

### CUJ 7: Scade il tempo

*   **Given**: Una persona sta guardando una sacchetta con 5 secondi rimasti.
*   **When**: Il tempo arriva a zero.
*   **Then**: Finestra e sacchetta spariscono, e il contenuto non esiste più.

### CUJ 8: Morire in una battaglia

*   **Given**: Una persona partecipa a una battaglia sull'isola.
*   **When**: Muore.
*   **Then**: Non compare nessuna sacchetta e rientra nella base con tutti i suoi
    oggetti.

## Technical Plan

### Da che cosa dipende

Ciò che serve è già nel gioco con la [città](city.md): la zona sicura, le
quantità nella borsa, l'attrezzo indossato e la firma di chi ha creato un oggetto.

Il lavoro si divide in due parti, da fare in quest'ordine:

1.  **Gold, sacchette e bottino dei nemici.** Costruisce tutto ciò che serve anche alla
    seconda parte e al mercato.
2.  **Sacchetta di chi muore, Spada di legno e stalliere.** Escono insieme: senza lo
    stalliere, chi perde il cavallo resterebbe a piedi.

### Che cosa succede quando qualcuno muore

```mermaid
flowchart TD
    A["Muore qualcuno"] --> B{"Chi?"}
    B -- "Un nemico" --> C["Estrae Gold e oggetti dalla scheda"]
    B -- "Un giocatore" --> D{"È in una battaglia?"}
    D -- "Sì" --> E["Conserva tutto, rientra nella base"]
    D -- "No" --> F["Svuota borsa ed equipaggiamento"]
    C --> G{"C'è qualcosa da lasciare?"}
    F --> G
    G -- "No" --> H["Nessuna sacchetta"]
    G -- "Sì" --> I["Oggetti in una sacchetta e Gold in un mucchietto, per 3 minuti"]
    F --> L["Premendo Rinasci torna in città"]
    L --> M["Senza armi: riceve la Spada di legno"]
```

*   Non serve controllare se il giocatore è in città: lì non può essere ferito.
*   Gli oggetti passano dal personaggio alla sacchetta nello stesso passo del server in
    cui muore. Non esiste un momento in cui sono in due posti o in nessuno.
*   Se il punto è già occupato da una sacchetta o da un mucchietto, ciò che cade si
    sposta sul posto libero più vicino. Dopo uno scontro di gruppo restano tutte cliccabili.

### Scheda di un nemico

```rust
#[enemy(
    key = "goblin",
    name = "Goblin",
    // vita, attacco e spell come oggi
    gold = between(4, 8),
    loot = [
        any_of(PLATE, 15.0),
        drop(HealingPotion, 5.0),
        drop(Wood, 40.0).times(1, 3),
        drop(FrostWolf, 1.0),
    ],
)]
```

*   `drop(oggetto, probabilità)` è un'estrazione. `times` aggiunge la quantità, che
    altrimenti vale 1.
*   `any_of(gruppo, probabilità)` lascia un solo oggetto scelto a caso dal gruppo. Serve a
    lasciare un elmo, un'armatura o un paio di scarpe: `PLATE` contiene i tre pezzi.
*   I controlli si fanno mentre il gioco si compila: probabilità sopra 0 e fino a 100,
    minimo non più alto del massimo, quantità 1 per ciò che non si somma.

L'esempio mostra tutte le forme possibili. I valori iniziali, da regolare giocando, sono
questi. "Quelli di oggi" vuol dire 15% per un elmo, un'armatura o un paio di scarpe e 1% per
il Lupo di brina.

| Nemico | Gold | Oggetti |
|---|---|---|
| Goblin | 4–8 | Quelli di oggi |
| Arciere scheletro | 5–10 | Quelli di oggi |
| Sciamano | 8–15 | Quelli di oggi |
| Vharok | 300–500 | Nessuno: gli oggetti restano nella cassa |

Il server tiene il conto dei Gold creati e di quelli tolti, come spiega il documento del
[mercato](mercato.md). I valori si correggono guardando quei numeri.

### Oggetti che restano al personaggio

Un campo nuovo della scheda, `bound = true`, vuol dire che l'oggetto non lascia mai il
suo proprietario: non finisce nella sacchetta, non si vende e non entra nella cassa del
drago. All'inizio lo usa solo la **Spada di legno**.

*   La riceve chi rinasce o entra nel mondo senza nessuna arma, né in mano né nella borsa.
    Così la ottiene anche chi si scollega mentre è morto.
*   Non si toglie dalla mano: si può solo sostituire, e allora sparisce. Altrimenti
    occuperebbe un posto della borsa per sempre.

`tradable = false` è diverso: l'oggetto non va al mercato, ma morendo si perde.

### Stalliere

```rust
#[npc(
    key = "stableman",
    name = "Tullio",
    trade = "Stalliere",
    sells = [(Horse, 200)],
)]
pub struct Stableman {}
```

*   `sells` è un campo nuovo di `#[npc]`: oggetti a prezzo fisso, sempre disponibili. Oggi
    contiene solo il cavallo.
*   La finestra è quella dell'artigiano, con il prezzo al posto della ricetta. Se i Gold
    non bastano il pulsante è spento, e se la borsa è piena non si paga niente.
*   I 200 Gold escono dal gioco, come le fee.
*   Finché c'è l'artigiano gratuito, che serve solo per le prove e dà anche le
    cavalcature, nessuno ha bisogno dello stalliere.

### Sacchetta sul server

Una sacchetta contiene nome, posizione, oggetti e tempo rimasto. Un mucchietto
contiene posizione, quantità di Gold e tempo rimasto. Non ha un numero
fisso di posti, perché deve contenere tutto ciò che un personaggio porta.

*   Gli oggetti a terra di oggi spariscono quando nessun giocatore è vicino. Le sacchette
    no: durano il loro tempo ovunque siano.
*   Da lontano non viaggiano in rete. Chi è vicino riceve posizione e nome.
*   Il contenuto arriva solo a chi l'ha aperta. Altrimenti un programma modificato
    potrebbe vedere quali sacchette vale la pena raggiungere.
*   Il tempo viaggia una volta sola, all'apertura. Poi lo conta il client, come per le
    ricariche. Decide sempre il server quando scade.

### Prendere un oggetto

```mermaid
sequenceDiagram
    participant A as Anna
    participant S as Server
    participant B as Bruno
    A->>S: Apri la sacchetta
    S-->>A: Contenuto e tempo rimasto
    B->>S: Apri la sacchetta
    S-->>B: Contenuto e tempo rimasto
    A->>S: Prendi l'elmo
    B->>S: Prendi l'elmo
    S-->>A: Elmo nella borsa
    S-->>B: Già preso, contenuto aggiornato
```

*   Ogni oggetto riceve un numero valido solo in quella sacchetta, mai riusato. Il client
    chiede quel numero, non la posizione nella finestra: se la griglia è cambiata nel
    frattempo, nessuno prende l'oggetto sbagliato. Il numero unico dell'oggetto non basta,
    perché oggi il client non lo riceve e un oggetto appena estratto non lo ha ancora.
*   Il server controlla a ogni richiesta che chi chiede sia vivo, vicino e abbia posto.
*   Si apre entro 1,8 caselle e si chiude oltre 4, come la cassa del drago. Si chiude
    anche andando KO, morendo o entrando in battaglia.
*   Essere colpiti non chiude la finestra, e da aperta si può camminare e combattere.

### Finestra

```
┌ Sacchetta di Luca ─────── 2:14 ┐ ┌ Inventario ───────────┐
│                                │ │  Equipaggiamento      │
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐    ▲ │ │                       │
│ │  ││  ││  ││  ││  ││  │    █ │ │  Borsa                │
│ └──┘└──┘└──┘└──┘└──┘└──┘    █ │ │ ┌──┐┌──┐┌──┐┌──┐      │
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐    ░ │ │ │  ││  ││  ││  │      │
│ │  ││  ││  ││  ││  ││  │    ▼ │ │ └──┘└──┘└──┘└──┘      │
│ └──┘└──┘└──┘└──┘└──┘└──┘      │ │                       │
│          [ Prendi tutto ]      │ │                       │
└────────────────────────────────┘ └───────────────────────┘
```

Caselle, icone e scheda dell'oggetto sono quelle dell'inventario. Negli ultimi 30 secondi
il tempo diventa rosso.

### Salvataggio

Oggi ogni personaggio si salva per conto suo. Se il server si fermasse tra il salvataggio
di chi perde una spada e quello di chi la prende, la spada esisterebbe due volte o
nessuna.

**La regola nuova:** tutto ciò che cambia in un passo del server si scrive nel database
in un'unica operazione, che riesce per intero o non lascia traccia. Comprende personaggi,
sacchette e ordini del mercato. Il gioco continua a non aspettare il database, come oggi.
Se il server si ferma, si perdono al massimo gli ultimi istanti, ma ciò che resta è sempre
la copia esatta di un momento passato.

| Tabella | Che cosa cambia |
|---|---|
| `characters` | Colonna `gold`, mai negativa, 1000 anche per chi esiste già |
| `sacks`, nuova | Sacchette e mucchietti: nome, posizione, Gold, secondi rimasti. Una riga con Gold e senza oggetti è un mucchietto |
| `items` | Un oggetto può stare anche in una sacchetta. Il database rifiuta un oggetto in due posti |
| `gold_totals`, nuova | Gold creati e tolti, divisi per motivo |

*   I secondi rimasti si salvano ogni 30 secondi e alla chiusura. Dopo un arresto
    improvviso una sacchetta può quindi durare fino a 30 secondi in più.
*   I Gold di un mucchietto scaduto contano come tolti.
*   Una riga salvata prima dei mucchietti, con Gold e oggetti insieme, all'avvio diventa
    una sacchetta e un mucchietto. Le due righe si scrivono nella stessa operazione: un
    server che si ferma prima ritrova la riga di prima.
*   Raccogliere un mucchietto salva nella stessa operazione i Gold del personaggio e la
    sua riga tolta.
*   Se il database rifiuta una scrittura per un errore, e non perché è irraggiungibile, il
    server si ferma. Continuare vorrebbe dire lavorare con una copia sbagliata.

### Regole scritte altrove che cambiano

*   `multiplayer.md` dice che chi muore torna con tutti i suoi oggetti e che ciò che è a
    terra non si salva.
*   `combattimento.md` esclude la perdita degli oggetti.
*   `drago.md` descrive il bottino uguale per tutti.

### Punti deboli accettati

*   **Il confine della città.** Chi è dentro può prendere da una sacchetta appena fuori
    senza essere ferito, oppure rientrare subito dopo averla svuotata.
*   **Rubare il bottino.** Chi aspetta vicino a un accampamento può prendere la sacchetta
    di un nemico sconfitto da altri. Fuori dalla città ci si difende combattendo.
*   **Il più vicino del gruppo prende i Gold.** Si nota soprattutto con i 300–500 del
    drago. Non essendoci uno scambio diretto, i compagni non hanno un modo comodo per
    dividerli dopo.
*   **A piedi senza Gold.** Chi perde il cavallo e ha meno di 200 Gold cammina finché non
    li guadagna.
*   **Distruggere per dispetto.** Oggi si può distruggere un oggetto della borsa anche
    durante uno scontro. Chi sta per morire può quindi negarlo al vincitore, ma solo uno
    alla volta e con una conferma.
*   **Agguati fuori dalle porte.** Le tre porte aiutano, ma non li impediscono.
*   **Aprire non costa tempo.** Chi arriva di corsa può svuotare una sacchetta con
    **Prendi tutto** e scappare.

## Alternatives Considered

### Bottino dei nemici riservato a chi ha combattuto

| Alternativa | Pro | Contro |
|---|---|---|
| Riservato per 30 secondi, poi di tutti | Protegge chi ha fatto la fatica | Basta un colpo per avere diritto. Due regole diverse per le sacchette |
| Solo di chi ha fatto più danni, con il suo gruppo | Nessuno può rubare | Chi è forte porta via i nemici ai più deboli |

**Scartate:** l'autore preferisce una regola sola per tutte le sacchette, chi arriva prima
prende.

### Gold divisi tra i compagni vicini

*   **Pro:** nel gruppo nessuno resta senza, soprattutto con il drago.
*   **Contro:** riceve la sua parte anche chi sta lì senza combattere.
*   **Scartata:** gli oggetti vanno a chi li prende, e i Gold seguono la stessa regola.

### Cavalcature che non si perdono

| Alternativa | Pro | Contro |
|---|---|---|
| Resta solo il cavallo | Nessuno rimane a piedi | Il cavallo non vale mai niente |
| Restano tutte | Si usa il cucciolo raro senza paura | Il premio più ambito esce dal full loot |

**Scartate:** si perdono tutte, e ricomprare il cavallo toglie Gold dal gioco.

### Il database decide e il gioco aspetta

Ogni oggetto preso si scriverebbe subito nel database, e il giocatore lo riceverebbe solo
dopo la conferma.

*   **Pro:** se il server si ferma non si perde nemmeno l'ultimo istante.
*   **Contro:** ogni clic aspetta il disco. Se il database rallenta, si blocca anche chi
    combatte.
*   **Scartata:** scrivere tutto il passo insieme evita già oggetti doppi o persi.

### Sacchette non salvate

*   **Pro:** nessuna tabella nuova, come gli oggetti a terra di oggi.
*   **Contro:** un riavvio del server distruggerebbe tutto ciò che è a terra, per esempio
    durante un aggiornamento.
*   **Scartata:** con il full loot dentro una sacchetta può esserci tutto ciò che una
    persona possiede.

## Detailed Implementation

Si fa in due consegne, dopo il [Deposito](deposito.md), che costruisce la
finestra con la griglia. Ogni consegna lascia il gioco funzionante.

### Consegna 1: Gold, sacchette e bottino dei nemici

**Schede**

| File | Azione | Perché |
|---|---|---|
| `crates/macros/src/lib.rs` | Modificare | Accetta `gold` e `loot` in `#[enemy]` |
| `crates/content/src/definition/loot.rs` | Creare | Significato di `between`, `drop`, `times` e `any_of`, con i controlli che fermano la compilazione |
| `crates/content/src/definition/actor.rs` | Modificare | La scheda di un personaggio contiene Gold e bottino, vuoti se non scritti |
| `crates/content/src/prelude.rs`, `definition/mod.rs` | Modificare | Rendono disponibili le parole nuove alle schede |
| `crates/content/src/actors/goblin.rs`, `archer.rs`, `shaman.rs`, `dragon.rs` | Modificare | Valori iniziali della tabella |

**Regole**

| File | Azione | Perché |
|---|---|---|
| `crates/rules/src/gold.rs` | Creare | Gold di un personaggio, aggiungere e togliere senza mai scendere sotto zero, conto di quelli creati e tolti |
| `crates/rules/src/items/sack.rs` | Creare | Sacchetta, tempo, apertura, prendere un oggetto, i Gold o tutto. Posto libero più vicino quando il punto è occupato |
| `crates/rules/src/items/drops.rs` | Riscrivere | Estrae il bottino dalla scheda. Spariscono gli oggetti sparsi a terra e la loro rimozione quando nessuno è vicino |
| `crates/rules/src/config.rs` | Modificare | Entra la durata di 3 minuti. Escono le probabilità di oggi, che passano nelle schede |
| `crates/rules/src/actors/enemies.rs`, `dragon.rs` | Modificare | Chi muore lascia una sacchetta |
| `crates/rules/src/actors/player/mod.rs`, `orders.rs`, `commands.rs` | Modificare | Aprire e prendere da una sacchetta sostituiscono il raccogliere da terra |
| `crates/rules/src/mounts.rs`, `battle/people.rs` | Modificare | Seguono il comando nuovo. Entrare in battaglia chiude la sacchetta |
| `crates/rules/src/net.rs` | Modificare | Nome e posizione a chi è vicino, contenuto solo a chi l'ha aperta, Gold solo al proprietario |

**Server**

| File | Azione | Perché |
|---|---|---|
| `crates/server/migrations/`, un file `gold_and_sacks.sql` | Creare | Colonna `gold`, tabelle `sacks` e `gold_totals`. Un oggetto può stare in una sacchetta invece che da un personaggio |
| `crates/server/src/storage.rs` | Modificare | Una scrittura sola per tutto ciò che è cambiato in un passo. Un oggetto che cambia proprietario non viene mai cancellato e ricreato, così `item_log` racconta il passaggio |
| `crates/server/src/records.rs` | Modificare | Alla fine di ogni passo raccoglie personaggi e sacchette cambiati. Ferma il server se il database rifiuta una scrittura |
| `crates/server/src/sacks.rs` | Creare | Rimette a terra le sacchette all'avvio e salva i secondi rimasti |
| `crates/server/src/people.rs` | Modificare | Il personaggio salvato contiene i Gold |

**Client e disegni**

| File | Azione | Perché |
|---|---|---|
| `crates/client/src/ui/inventory/container.rs` | Modificare | Aggiunge tempo rimasto, riquadro dei Gold e **Prendi tutto** |
| `crates/client/src/ui/inventory/view.rs`, `ui/stats.rs` | Modificare | Mostrano i Gold del giocatore |
| `crates/client/src/input.rs` | Modificare | Clic su una sacchetta, avvisi "già preso" e "borsa piena" |
| `crates/client/src/render/sprites/items.rs`, `cover.rs`, `names.rs` | Modificare | Disegnano la sacchetta e il nome al posto dell'oggetto a terra |
| `crates/client/src/audio/hear.rs`, `tools/sounds/src/effects.rs` | Modificare | Suono delle monete e della sacchetta |
| `tools/atlas/src/icons.rs`, `scenery.rs` | Modificare | Sacchetta e icona dei Gold |

### Consegna 2: full loot, Spada di legno e stalliere

| File | Azione | Perché |
|---|---|---|
| `crates/macros/src/lib.rs` | Modificare | Accetta `bound` negli oggetti e `sells` negli NPC. Un NPC può fare un mestiere solo |
| `crates/content/src/definition/item.rs`, `npc.rs` | Modificare | Significato dei due campi e controlli |
| `crates/content/src/items/weapons/wooden_sword.rs` | Creare | Spada con le spell della Spada e valori più bassi, `bound = true` |
| `crates/content/src/npcs/stableman.rs` | Creare | Scheda dello stalliere |
| `crates/rules/src/actors/player/respawn.rs` | Modificare | Alla morte fuori da una battaglia svuota il personaggio in una sacchetta. Al ritorno dà la Spada di legno a chi non ha armi |
| `crates/rules/src/items/inventory.rs` | Modificare | Svuotare tutto tranne ciò che è `bound`. La Spada di legno si può solo sostituire |
| `crates/rules/src/items/chest.rs`, `vault.rs` | Modificare | Rifiutano ciò che è `bound` |
| `crates/rules/src/items/crafting.rs` | Modificare | Comprare a prezzo fisso, sullo stesso percorso della creazione |
| `crates/rules/src/world/city.rs` | Modificare | Posto dello stalliere, vicino alla porta est. Cambia `PROTOCOL` |
| `crates/server/src/people.rs` | Modificare | Chi entra senza armi riceve la Spada di legno |
| `crates/client/src/ui/crafting.rs` | Modificare | Prezzo al posto della ricetta |
| `tools/atlas/src/icons.rs`, `characters.rs` | Modificare | Spada di legno e stalliere |

### Prove

| File | Che cosa controlla |
|---|---|
| `crates/content/tests/published.rs` | Ogni bottino si può ottenere, e la Spada di legno ha un nome fisso nei salvataggi |
| `crates/rules/tests/sacks.rs`, nuovo | CUJ da 1 a 7: contenuto, tempo, due persone sullo stesso oggetto, borsa piena, distanza |
| `crates/rules/tests/enemies.rs`, `dragon.rs` | Gold e probabilità della scheda su molte estrazioni |
| `crates/rules/tests/fight.rs` | KO da mostro anche dopo danni PvP: nessuna perdita al rialzo o se l'esecuzione si interrompe. Una sola sacchetta se l'esecuzione riesce e ci sono oggetti |
| `crates/rules/tests/battle.rs` | CUJ 8: in battaglia non si perde niente |
| `crates/rules/tests/fight.rs` | La Spada di legno sconfigge un goblin |
| `crates/server/tests/storage.rs` | Il database fermato dopo ogni scrittura: nessun oggetto doppio o perso, somma dei Gold giusta |
| `crates/client/tests/online/saves.rs` | Una sacchetta sopravvive a un riavvio. Chi muore da scollegato perde gli oggetti |
| `crates/client/tests/interface.rs` | Finestra, conto alla rovescia, **Prendi tutto** |
| `apps/client/examples/benchmark.rs` | 200 sacchette e 20 persone che combattono, 99% dei passi sotto gli 8 millisecondi |

### Documenti

Si aggiornano `multiplayer.md`, `combattimento.md`, `drago.md` e `mounts.md` dove dicono
che morendo non si perde niente o descrivono il bottino di oggi. `content.md` spiega i
campi nuovi.
