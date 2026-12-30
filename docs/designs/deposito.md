# Deposito: una cassa dove tenere gli oggetti al sicuro

*   **Author:** Alessandro Bruno
*   **Status:** Approved
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

In città c'è una cassa, il **Deposito**. Cliccandola si apre una finestra dove ognuno mette
e riprende i propri oggetti. Ciò che è nel Deposito non si perde morendo.

## The Problem

1.  **Tutto ciò che si possiede è sempre a rischio.** Con il full loot, descritto nel
    documento del [loot](loot.md), chi muore perde borsa ed equipaggiamento. Oggi
    non esiste un posto dove lasciare qualcosa prima di uscire.
2.  **La borsa è piccola.** Ha 64 posti. Chi raccoglie materiali per creare un oggetto la
    riempie in fretta e può solo distruggere ciò che avanza.
3.  **Il mercato verrebbe usato al suo posto.** Un oggetto in vendita è al sicuro. Senza un
    deposito, molti metterebbero in vendita a prezzi assurdi ciò che vogliono conservare.

### Rischi da tenere presenti

*   **Il full loot pesa meno.** Chi tiene da parte tre equipaggiamenti di riserva perde solo
    quello che indossa. È lo scopo del Deposito, ma se è troppo grande gli oggetti si
    accumulano e al mercato nessuno compra più.
*   **Confusione con la cassa del drago.** Quella è comune: chi arriva primo prende. Le due
    casse devono avere aspetto e nome diversi, altrimenti qualcuno lascia lì i propri
    oggetti credendoli al sicuro.
*   **Il centro della città si riempie.** Mercato, artigiana e Deposito attirano tutti nello
    stesso punto.

## Goals

### La cassa

*   Si trova al centro della città, dentro la zona sicura, e si riconosce dalla cassa del
    drago per aspetto e per il nome **Deposito** scritto sopra.
*   Cliccandola il personaggio si avvicina e la finestra si apre. Allontanandosi si chiude.
*   Fuori dalla città non si può aprire in nessun modo.
*   Aggiungere una seconda cassa nella stessa città vuol dire aggiungere una riga alla
    mappa. Mostra lo stesso contenuto, come più NPC aprono lo stesso mercato. Una città
    nuova avrà invece un Deposito separato.

### Il contenuto

*   È **personale**. Tutti cliccano la stessa cassa, ma ognuno vede solo i propri oggetti.
*   Resta quando si muore, quando ci si scollega e quando il server si riavvia. Non scade.
*   Ha 48 posti, **uguali per tutti**. Non se ne possono avere altri.
    I materiali si sommano fino a 99 per posto.
*   Ci si può mettere tutto, anche ciò che non si può vendere. Fa eccezione la Spada di
    legno, che resta sempre al personaggio.
*   Gli oggetti restano gli stessi esemplari, con numero, creatore e spell scelte.
*   I Gold non si depositano, perché morendo non si perdono.

### La finestra

*   Il Deposito è una griglia che scorre in una barra a sinistra, come quella della gilda,
    con l'inventario a destra. Si vede una barra sinistra alla volta.
*   Un oggetto si sposta trascinandolo o con Maiusc + clic, in entrambe le direzioni. Il
    clic destro sulla borsa indossa anche qui. Ctrl + clic divide un mucchio.
*   Il campo **Cerca** e i filtri scuriscono nella scheda ciò che non corrisponde.
*   Il pulsante **Deposita materiali** svuota la borsa dai materiali con un clic. Prima
    riempie i mucchi già presenti.
*   Passando il mouse su un oggetto se ne legge la scheda. In alto si vede quanti posti
    sono occupati.
*   Se non c'è posto, un avviso lo dice e l'oggetto resta dov'era.
*   Si deposita anche dall'equipaggiamento, ma durante uno scontro ciò che si indossa non
    si tocca, come oggi.

### Limiti misurabili

*   Un oggetto non esiste mai due volte e non sparisce. Una prova ferma il server in ogni
    punto di uno spostamento e ricontrolla.
*   La finestra mostra il contenuto entro un quarto di secondo dall'arrivo alla cassa,
    provando sul Mac M1.
*   Nessun giocatore riceve mai informazioni sul Deposito di un altro, nemmeno con un
    programma modificato.

## Non-Goals

*   **Deposito condiviso** con il gruppo o con una gilda.
*   **Dare un oggetto a un altro giocatore** attraverso la cassa.
*   **Creare o vendere usando ciò che è nel Deposito.** Artigiana e mercato guardano solo la
    borsa: prima si ritira.
*   **Trasporto automatico** tra i Depositi di città diverse.
*   **Deposito nella partita in solitaria**, che non salva niente. In futuro il gioco sarà
    solo online.
*   **Riordinare il Deposito.** Si riordina solo la borsa: nel Deposito si cerca e si filtra.

## Open Questions

Nessuna.

## Critical User Journeys (CUJs)

### CUJ 1: Mettere al sicuro prima di uscire

*   **Given**: Una persona ha nella borsa un arco di riserva e 60 metalli.
*   **When**: Clicca il Deposito, sposta l'arco e preme **Deposita materiali**.
*   **Then**: La borsa si svuota. Se poi muore fuori dalla città, arco e metalli sono ancora
    nel Deposito.

### CUJ 2: Ripartire dopo una sconfitta

*   **Given**: Luca ha perso tutto e rinasce in città con la Spada di legno.
*   **When**: Apre il Deposito e trascina addosso l'equipaggiamento di riserva.
*   **Then**: È di nuovo pronto senza comprare niente.

### CUJ 3: Due persone alla stessa cassa

*   **Given**: Anna e Bruno aprono il Deposito nello stesso momento.
*   **When**: Anna ci mette un elmo.
*   **Then**: L'elmo compare solo nella finestra di Anna.

### CUJ 4: Il Deposito è pieno

*   **Given**: Restano un posto libero e un mucchio da 90 legni.
*   **When**: Una persona preme **Deposita materiali** con 20 legni, 10 pietre e 10 metalli.
*   **Then**: 9 legni completano il mucchio e gli altri 11 prendono l'ultimo posto. Pietre
    e metalli restano nella borsa, e un avviso dice che il Deposito è pieno.

### CUJ 5: Il server si ferma

*   **Given**: Una persona sposta una spada nel Deposito.
*   **When**: Il server si ferma in quell'istante e viene riavviato.
*   **Then**: La spada è nella borsa oppure nel Deposito, mai in tutti e due e mai in
    nessuno.

### CUJ 6: Fuggire in città con il bottino

*   **Given**: Una persona ha svuotato una sacchetta ed è inseguita.
*   **When**: Entra in città e raggiunge il Deposito.
*   **Then**: Può depositare ciò che ha nella borsa. Ciò che indossa si sblocca dopo la fine
    dello scontro.

## Technical Plan

### Da che cosa dipende

Ciò che serve è già nel gioco con la [città](city.md). Il Deposito non ha
bisogno dei Gold né del mercato, quindi **si può fare per primo**. Deve uscire prima del
full loot, o insieme: altrimenti ci sarebbe un periodo in cui tutto è a rischio e niente si
può mettere da parte.

### Come funziona

```mermaid
flowchart LR
    C["Client: clic sulla cassa"] --> W["Il personaggio si avvicina"]
    W --> S["Server: segna che è al Deposito"]
    S --> F["Client: apre la finestra"]
    F -- "sposta oggetto" --> R{"Server: è vicino? C'è posto?"}
    R -- "Sì" --> M["Sposta tra borsa e Deposito"]
    R -- "No" --> N["Non cambia niente"]
    M --> D[("Database: un solo salvataggio")]
```

*   La cassa è un punto fisso della mappa, come gli artigiani. Client e server lo conoscono
    già, quindi non viaggia in rete.
*   Si apre entro 1,8 caselle e si chiude oltre 4. Si chiude anche alla morte, entrando in
    battaglia o con Esc. Sono le regole di artigiani e cassa del drago.
*   È aperta una finestra sola alla volta: aprire il Deposito chiude quella dell'artigiana o
    del mercato.

### Il contenuto sul server

*   I 48 posti appartengono al personaggio, accanto a borsa ed equipaggiamento. Si leggono
    quando entra nel gioco e si salvano insieme al resto.
*   Per le regole sono un **posto** in più tra quelli che possono contenere un oggetto. Lo
    spostamento usa la funzione che già scambia due oggetti e unisce due mucchi uguali. Non
    nasce un secondo modo di spostare, con errori propri.
*   La morte svuota borsa ed equipaggiamento. Non tocca il Deposito, perché è un elenco
    separato.
*   Un oggetto con `bound = true`, descritto nel documento del [loot](loot.md),
    viene rifiutato.

### Rete

*   Il contenuto si invia solo al proprietario: una volta all'ingresso, poi a ogni
    cambiamento. Quando si clicca la cassa è già sul computer, quindi la finestra non
    aspetta.
*   Per spostare un oggetto si usa il comando di oggi, con il posto nuovo. Si aggiungono
    aprire, chiudere e **Deposita materiali**.
*   Un programma modificato può chiedere di spostare un oggetto da lontano. Il server
    risponde di no, perché accetta solo chi ha segnato come presente alla cassa.

### Salvataggio

La tabella `items` riceve due colonne:

| Colonna | Che cosa contiene |
|---|---|
| `vault` | Il posto nel Deposito, da 0 a 47. Vuota per ciò che sta altrove |
| `vault_city` | La città del Deposito. Oggi ce n'è una sola |

*   Il database rifiuta un oggetto che è insieme nella borsa e nel Deposito, e due oggetti
    nello stesso posto.
*   Borsa e Deposito sono dello stesso personaggio, che si salva già in un'unica
    operazione. Il server fermato a metà non può quindi duplicare niente.
*   I personaggi esistenti trovano il Deposito vuoto.

### Finestra

```
┌ Deposito ───────────────── 17/48 ┐ ┌ Inventario ───────────┐
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐      ▲ │ │  Equipaggiamento      │
│ │  ││  ││  ││  ││  ││  │      █ │ │                       │
│ └──┘└──┘└──┘└──┘└──┘└──┘      █ │ │  Borsa                │
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐      ░ │ │ ┌──┐┌──┐┌──┐┌──┐      │
│ │  ││  ││  ││  ││  ││  │      ▼ │ │ │  ││  ││  ││  │      │
│ └──┘└──┘└──┘└──┘└──┘└──┘        │ │ └──┘└──┘└──┘└──┘      │
│       [ Deposita materiali ]     │ │                       │
└──────────────────────────────────┘ └───────────────────────┘
```

È la stessa finestra della sacchetta, con contenuto e pulsante diversi. Si costruisce una
volta sola e chi arriva secondo la riusa.

### Aspetto della cassa

Serve un disegno nuovo: una cassa grande di legno chiaro con rinforzi di ferro, che occupa
una casella. Quella del drago resta più piccola e scura. Sopra c'è la scritta **Deposito**,
come i nomi degli artigiani.

### Punti deboli accettati

*   **Chi fugge con il bottino si salva** se raggiunge la cassa. È la stessa protezione che
    la città dà a chiunque entri.
*   **Personaggi finti come depositi in più.** Chi crea un secondo account ha altri 48 posti,
    ma non ha un modo comodo per passare gli oggetti da uno all'altro senza rischiarli.
*   **I materiali riempiono il Deposito.** Tra legno, pietra, metallo e scaglie i tipi sono
    dieci. Chi li raccoglie tutti occupa almeno 10 posti su 48.

## Alternatives Considered

### Altri posti da comprare con i Gold

*   **Pro:** dà uno scopo ai Gold e ne toglie dal gioco.
*   **Contro:** chi gioca da più tempo accumula di più e soffre meno il full loot.
*   **Scartata:** l'autore vuole la stessa possibilità di conservare per tutti.

### Una cassa comune, come quella del drago

*   **Pro:** esiste già e permette di lasciare oggetti a un amico.
*   **Contro:** chiunque può svuotarla. Non mette al sicuro niente.
*   **Scartata:** non risolve il problema principale.

### Usare il mercato come deposito

*   **Pro:** nessun sistema in più. Un oggetto in vendita è già al sicuro.
*   **Contro:** il mercato si riempie di prezzi assurdi, e mettere un ordine ha una fee.
*   **Scartata:** chi compra non distinguerebbe più le offerte vere.

### Un solo Deposito per tutte le città

*   **Pro:** gli oggetti si ritrovano ovunque.
*   **Contro:** basta depositare in una città e ritirare nell'altra per trasportare merci
    senza rischio. I mercati separati per città non avrebbero più prezzi diversi.
*   **Scartata:** ogni città ha il proprio, come i mercati.

### Inviare il contenuto solo quando si apre la cassa

*   **Pro:** pochi dati in meno all'ingresso.
*   **Contro:** la finestra comparirebbe vuota per un istante, e servirebbe una richiesta in
    più da gestire.
*   **Scartata:** 48 oggetti pesano poco, e averli già pronti è più semplice.

## Detailed Implementation

Il Deposito si realizza per primo, in una consegna sola. I nomi dei file nuovi si possono
cambiare scrivendo il codice, i compiti no.

### Contenuto e regole

| File | Azione | Perché |
|---|---|---|
| `crates/rules/src/config.rs` | Modificare | Numero di posti, 48 |
| `crates/rules/src/items/vault.rs` | Creare | Contenuto del Deposito di un personaggio e segno "è alla cassa". Chiusura quando ci si allontana o si muore. **Deposita materiali** |
| `crates/rules/src/items/inventory.rs` | Modificare | Il Deposito diventa un posto in più tra borsa, equipaggiamento e cassa del drago. Scambio e unione dei mucchi restano una funzione sola |
| `crates/rules/src/items/mod.rs` | Modificare | Registra il modulo nuovo |
| `crates/rules/src/actors/player/mod.rs` | Modificare | Comandi per aprire, chiudere e depositare i materiali. Ordine di camminare fino alla cassa |
| `crates/rules/src/actors/player/orders.rs` | Modificare | Cammina fino a 1,8 caselle, poi mette il segno, come per gli artigiani |
| `crates/rules/src/actors/player/commands.rs` | Modificare | Accetta spostamenti verso il Deposito solo da chi ha il segno |
| `crates/rules/src/battle/people.rs` | Modificare | Entrare in battaglia toglie il segno |
| `crates/rules/src/world/city.rs` | Modificare | Posizione della cassa, all'inizio 4 caselle a est e 4 a sud del centro. La casella è bloccata |
| `crates/rules/src/net.rs` | Modificare | Contenuto e segno viaggiano solo verso il proprietario. Cambia `PROTOCOL`, perché cambia la città |

### Server

| File | Azione | Perché |
|---|---|---|
| `crates/server/migrations/`, un file `vault.sql` con il primo numero libero | Creare | Colonne `vault` e `vault_city`. Il controllo "un oggetto in un posto solo" comprende il Deposito. Due oggetti non possono occupare lo stesso posto |
| `crates/server/src/storage.rs` | Modificare | Legge e scrive il Deposito insieme all'inventario, nella stessa operazione |
| `crates/server/src/people.rs` | Modificare | Il personaggio salvato contiene anche il Deposito. Chi perde la connessione chiude la finestra |
| `crates/server/src/records.rs` | Modificare | Salva anche quando cambia solo il Deposito |

### Client

| File | Azione | Perché |
|---|---|---|
| `crates/client/src/ui/inventory/container.rs` | Creare | Finestra con griglia che scorre, titolo e pulsante. La riusa la sacchetta |
| `crates/client/src/ui/inventory/mod.rs`, `view.rs`, `hands.rs` | Modificare | Aprono la finestra accanto all'inventario. Trascinamento e clic destro nelle due direzioni |
| `crates/client/src/ui/inventory/discard.rs` | Modificare | Non si distrugge un oggetto trascinandolo fuori dal Deposito |
| `crates/client/src/ui/settings.rs` | Modificare | Esc chiude prima il Deposito, poi apre le impostazioni |
| `crates/client/src/input.rs` | Modificare | Clic sulla cassa e avviso "Il Deposito è pieno" |
| `crates/client/src/render/city.rs`, `names.rs` | Modificare | Disegnano la cassa e la scritta **Deposito** |
| `crates/client/src/audio/hear.rs` | Modificare | Suono di apertura e di spostamento |
| `tools/atlas/src/city.rs` | Modificare | Disegno della cassa. `crates/client/src/render/frames.rs` si rigenera |

### Prove

| File | Che cosa controlla |
|---|---|
| `crates/rules/tests/vault.rs`, nuovo | CUJ 1, 3, 4 e 6: spostare, mucchi, posti finiti, distanza, morte. Nessun pezzo si crea o si perde |
| `crates/rules/tests/city.rs` | Dalla partenza si arriva alla cassa, e le porte restano libere |
| `crates/server/tests/storage.rs` | CUJ 5: il contenuto torna uguale dopo un riavvio, e il database rifiuta un oggetto in due posti |
| `crates/client/tests/online/saves.rs` | CUJ 2 e 3: due persone vedono contenuti diversi, e dopo un rientro il contenuto c'è ancora |
| `crates/client/tests/interface.rs` | Apertura, trascinamento, **Deposita materiali**, Esc |

### Documenti

`docs/designs/city.md` nomina la cassa tra le cose della città. `docs/designs/multiplayer.md`
aggiunge il Deposito a ciò che si salva.
