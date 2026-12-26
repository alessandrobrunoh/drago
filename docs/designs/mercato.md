# Mercato: Gold, ordini e fee

*   **Author:** Alessandro Bruno
*   **Status:** Approved
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

I giocatori possono vendersi oggetti e materiali attraverso un mercato, anche
quando l'altra persona non sta giocando. Si paga con una valuta nuova, i **Gold**.

Un mercato è un elenco di ordini che appartiene a un luogo. Ci si entra parlando
con un NPC, e più NPC possono aprire lo stesso mercato. All'inizio i mercati sono
due, **Mercato** e **Mercato nero**, con ordini e fee separati. Quando il mondo avrà
altre città, ognuna avrà il proprio.

## The Problem

1.  **Quello che non serve non vale niente.** Chi raccoglie molto legno o trova una
    seconda spada può solo tenerli o buttarli.
2.  **Ognuno deve fare tutto da solo.** Chi preferisce combattere deve comunque
    raccogliere, e chi preferisce raccogliere non ha nessuno a cui vendere.
3.  **Non c'è un modo sicuro di scambiare.** L'unico passaggio possibile oggi è
    lasciare un oggetto nella cassa del drago e sperare che lo prenda la persona
    giusta.
4.  **Non esiste una valuta**, quindi nemmeno un modo di dire quanto vale una cosa.

### Rischi da tenere presenti

*   **Troppi Gold o troppo pochi.** I nemici ne creano di nuovi, come descritto nel
    documento del [loot](loot.md). Una vendita li sposta soltanto, e le fee
    li tolgono dal gioco. Se i nemici ne danno più di quanti ne tolgono le fee, i
    prezzi salgono senza fine. Se ne danno troppo pochi, nessuno può più comprare.
    Percentuali e bottino vanno quindi regolati insieme.
*   **Il mercato come cassaforte.** Morendo si perdono gli oggetti che si hanno
    addosso, ma non quelli in vendita o nei Ritiri. Lo limitano la fee per mettere un
    ordine, la scadenza e i 20 posti. Per conservare un oggetto c'è il
    [Deposito](deposito.md).
*   **Account finti.** Un account nuovo è gratuito e porta 1000 Gold più gli oggetti
    iniziali. Basta comprare un legno a 1000 Gold dal proprio secondo personaggio
    per trasferirli.
*   **Pochi giocatori.** Con cinque persone collegate un mercato è quasi sempre
    vuoto. Dividerlo in due lo svuota ancora di più.
*   **Duplicazioni.** Oggi il server tiene l'inventario in memoria e lo copia nel
    database poco dopo. Per una vendita non basta: se il server si ferma a metà, un
    oggetto potrebbe esistere due volte, oppure i Gold sparire.

## Goals

### Gold

*   Ogni personaggio ha una quantità di Gold, un numero intero mai negativo. Non
    occupa posti nella borsa e non si perde morendo.
*   Un personaggio nuovo parte con 1000 Gold. Ricevono 1000 Gold, una volta sola,
    anche quelli che esistono già.
*   Se ne guadagnano vendendo ad altri giocatori e sconfiggendo nemici.
*   I Gold si vedono nell'inventario, nella finestra delle statistiche e in quella
    del mercato. Solo il proprietario vede i propri.

### Mercati e NPC

*   Ogni mercato ha i propri ordini. Ciò che si vende nel Mercato non compare nel
    Mercato nero.
*   Più NPC possono aprire lo stesso mercato e mostrano gli stessi ordini. Si può
    mettere un ordine da uno e ritirare dall'altro.
*   Per usare il mercato bisogna stare vicino a uno dei suoi NPC. Allontanandosi la
    finestra si chiude.
*   Aggiungere un mercato o un NPC significa scrivere una scheda, come per oggetti
    e spell. Il codice non cambia.

### Quattro modi di comprare e vendere

| Azione | Che cosa succede |
|---|---|
| **Compra subito** | Prende gli oggetti in vendita, dal prezzo più basso |
| **Vendi subito** | Consegna a chi ha un ordine di acquisto, dal prezzo più alto |
| **Ordine di vendita** | Mette in vendita al prezzo scelto e aspetta un compratore |
| **Ordine di acquisto** | Offre un prezzo e aspetta un venditore |

*   Per i materiali si sceglie la quantità. Un ordine può essere soddisfatto poco
    per volta, da persone diverse.
*   Armi, vestiti e attrezzi si vendono **uno per uno**, anche se sono uguali o
    creati dalla stessa persona. Chi compra vede creatore e spell scelte, e riceve
    proprio l'esemplare che ha scelto. L'oggetto li conserva.
*   Un ordine di acquisto per una Spada 2 accetta qualsiasi Spada 2. Il venditore
    sceglie quale consegnare.
*   Se un ordine nuovo incontra subito un ordine già presente, si conclude al prezzo
    di quello che c'era prima.
*   Non si può comprare da sé stessi.

### Ordini in attesa

*   Mettendo in vendita, l'oggetto esce dalla borsa. Offrendo un acquisto, i Gold
    escono dal personaggio. Nessuno può quindi promettere ciò che non ha più.
*   Gli ordini restano validi quando chi li ha messi è scollegato, e dopo un riavvio
    del server.
*   I Gold di una vendita arrivano subito al venditore, anche se è scollegato. Gli
    oggetti comprati con un ordine aspettano in una scheda **Ritiri**, presso gli
    NPC di quel mercato.
*   Un ordine si può annullare. Gli oggetti non venduti vanno nei Ritiri, perché la borsa
    può essere piena. I Gold non spesi tornano subito al personaggio, che non ha limiti.
*   **Mettere un ordine costa** una percentuale del suo valore, di vendita o di acquisto.
    Si paga subito e non si riceve indietro, nemmeno annullandolo. La parte che si
    conclude all'istante non la paga, perché non resta in attesa.
*   Un ordine **scade dopo 30 giorni**. Quello che resta segue la stessa strada di quando lo
    si annulla.
*   Ogni persona ha **20 posti** in ogni mercato, contando insieme ordini aperti e cose nei
    Ritiri. Con 20 posti occupati non si possono mettere altri ordini.

### Fee

*   Ogni mercato ha la propria fee, in percentuale. Ogni NPC ne aggiunge una sua.
*   La fee dell'NPC dipende dalla distanza dal centro della città: quello al centro
    è il più comodo e il più caro.
*   La fee di una vendita la paga **chi vende**, togliendola da ciò che riceve. Chi compra
    paga esattamente il prezzo che vede.
*   Conta l'NPC usato da chi vende. Per un ordine di vendita è quello dove lo si è messo, e
    la percentuale resta quella fino alla fine.
*   Prima di confermare, chi vende vede prezzo, fee del mercato, fee dell'NPC e quanto
    riceverà. Chi mette un ordine vede anche la fee per metterlo.
*   Le fee si arrotondano per eccesso al Gold intero, altrimenti tante vendite da
    pochi Gold non pagherebbero niente.
*   Le fee escono dal gioco. Non vanno a nessun giocatore.
*   Il **Mercato nero** funziona come il Mercato e sta nella stessa città. Cambiano solo le
    fee. La somma è la stessa, altrimenti si userebbe solo il più economico:

| Mercato | Fee di una vendita | Fee per mettere un ordine |
|---|---|---|
| Mercato | 3% | 1% |
| Mercato nero | 1% | 3% |

### Oggetti vendibili

*   Ogni scheda dice se l'oggetto si può vendere, con `tradable = true` o `false`.
    Se non è scritto vale `true`.
*   Un oggetto non vendibile lo dice nella sua descrizione, e nella finestra del
    mercato compare spento.
*   Si vende solo ciò che è nella borsa, non ciò che si indossa.

### Limiti misurabili

*   La somma dei Gold dei personaggi, di quelli bloccati negli ordini, di quelli a terra
    nelle sacchette e di quelli tolti dal gioco è sempre uguale ai Gold creati. Una prova
    ferma il server in ogni punto di una vendita e ricontrolla la somma, e che nessun
    oggetto manchi o esista due volte.
*   Con 10.000 ordini aperti, un acquisto si conclude entro mezzo secondo e la prima
    pagina di risultati compare entro un quarto di secondo, provando sul Mac M1.
*   Il mercato non rallenta il combattimento: con 20 persone che combattono e altre
    20 che comprano, il 99% dei passi del server dura meno di 8 millisecondi.

## Non-Goals

*   **Mercato in solitaria.** Serve il server. In futuro il gioco sarà solo online:
    togliere la partita in solitaria è un lavoro a parte.
*   **Scambio diretto tra due giocatori.**
*   **Perdita degli oggetti alla morte e bottino dei nemici.** Sono nel documento del
    [loot](loot.md).
*   **Aste con rilanci.** I prezzi sono fissi.
*   **Mercato unico tra città** e trasporto automatico da un mercato all'altro.
*   **Nuove città.** I due mercati iniziali stanno nella città già progettata.
*   **Comprare Gold con soldi veri.**
*   **Artigiano gratuito.** Serve solo per le prove e verrà tolto, quindi il mercato
    non ne tiene conto.
*   **Grafici con la storia dei prezzi.** Si mostra solo l'ultimo prezzo pagato.

## Open Questions

Nessuna.

## Critical User Journeys (CUJs)

### CUJ 1: Vendere quello che si è raccolto

*   **Given**: Una persona ha 40 legni di tier 1 ed è vicina a un NPC del Mercato.
*   **When**: Mette in vendita 30 legni a 5 Gold l'uno e si scollega.
*   **Then**: Nella borsa restano 10 legni. Chi apre il Mercato vede i 30 in vendita.
    Quando qualcuno ne compra 12, l'ordine scende a 18 e al rientro il venditore
    trova i Gold.

### CUJ 2: Comprare una quantità a prezzi diversi

*   **Given**: Sono in vendita 10 metalli a 8 Gold e 20 a 9 Gold.
*   **When**: Una persona chiede di comprarne subito 15.
*   **Then**: Vede il totale di 125 Gold e non paga altro. Confermando riceve 10 pezzi a 8
    e 5 a 9. Se nel frattempo qualcuno ha preso quelli a 8, non paga più di quanto
    ha confermato: riceve solo i pezzi che rientrano nella somma, oppure un avviso.

### CUJ 3: Aspettare il prezzo giusto

*   **Given**: Una persona ha 600 Gold e vuole una Spada 2.
*   **When**: Mette un ordine di acquisto a 400 Gold. Il giorno dopo un'altra persona
    usa **Vendi subito** con la propria Spada 2.
*   **Then**: Il venditore riceve i Gold sul momento. Il compratore trova la spada
    nei Ritiri, con creatore e spell scelte dal proprietario precedente.

### CUJ 4: Scegliere un esemplare

*   **Given**: Tre Archi 2 sono in vendita, con creatori e prezzi diversi.
*   **When**: Una persona apre la voce Arco 2.
*   **Then**: Vede tre righe separate, passa il mouse su ognuna per leggerne la
    scheda e compra proprio quella scelta.

### CUJ 5: Stesso mercato, NPC diversi

*   **Given**: Un NPC del Mercato sta al centro della città e uno vicino a una porta.
*   **When**: Una persona apre il Mercato da entrambi per vendere una spada a 400 Gold.
*   **Then**: Gli ordini sono identici. Dall'NPC vicino alla porta la fee è più bassa, e la
    finestra mostra prima della conferma che riceverà qualche Gold in più.

### CUJ 6: Due mercati separati

*   **Given**: Una persona ha messo in vendita del legno nel Mercato.
*   **When**: Apre il Mercato nero.
*   **Then**: Il suo ordine non c'è, e nemmeno i suoi Ritiri dell'altro mercato.

### CUJ 7: Il server si ferma durante una vendita

*   **Given**: Una persona conferma un acquisto.
*   **When**: Il server si ferma in quell'istante e viene riavviato.
*   **Then**: La vendita è avvenuta per intero o non è avvenuta. Oggetto e Gold sono
    in un posto solo.

### CUJ 8: Un oggetto che non si vende

*   **Given**: Un oggetto ha `tradable = false`.
*   **When**: Il proprietario apre il mercato, oppure un programma modificato prova a
    metterlo in vendita.
*   **Then**: La finestra lo mostra spento e spiega perché. Il server rifiuta comunque
    la richiesta.

## Technical Plan

### Da che cosa dipende

*   **[Città](city.md)**, già nel gioco: dà gli NPC, le quantità nella borsa e
    la firma di chi ha creato un oggetto.
*   **Prima parte del [loot](loot.md)**, ancora da fare: porta i Gold e il
    salvataggio in un'unica operazione.

Il mercato si realizza quindi dopo quella parte.

### Chi decide

```mermaid
flowchart LR
    P["Client: finestra del mercato"] -- "richiesta" --> S["Server: ordini in memoria"]
    S -- "risposta" --> P
    S -- "tutto il passo insieme" --> D[("Database")]
    D -- "solo all'avvio" --> S
```

Gli ordini stanno nella memoria del server, come già i personaggi. Il database ne
conserva la copia. Due acquisti dello stesso oggetto non possono incrociarsi, perché il
server ne esegue uno alla volta. All'avvio gli ordini si leggono tutti prima di accettare
giocatori.

### Schede

```rust
#[market(key = "market", name = "Mercato", fee = 3.0, order_fee = 1.0)]
pub struct Market {}

#[market(key = "black_market", name = "Mercato nero", fee = 1.0, order_fee = 3.0)]
pub struct BlackMarket {}

#[npc(key = "merchant", name = "Ezio", trade = "Mercante", opens = Market)]
pub struct Merchant {}
```

*   `opens` è un campo nuovo di `#[npc]`. Un NPC apre un mercato oppure crea oggetti, come
    l'artigiana di oggi, non tutte e due le cose.
*   Ogni NPC è una persona con una sua scheda e un posto nella città. Un secondo mercante
    dello stesso mercato è un'altra scheda con lo stesso `opens`.
*   All'inizio ci sono due mercanti, uno al centro e uno vicino a una porta, e un NPC per il
    Mercato nero.
*   La fee dell'NPC non si scrive: si calcola dalla distanza dal centro. Vale 2% al centro
    e scende in modo regolare fino a 0% al bordo della città, a 20 caselle.
*   `tradable` è un campo della scheda dell'oggetto. Gli oggetti `bound`, descritti nel
    documento del loot, non si vendono mai.

Le percentuali sono valori iniziali da regolare giocando.

### Un ordine

| Dato | Ordine di vendita | Ordine di acquisto |
|---|---|---|
| Mercato, proprietario, tipo di oggetto | Sì | Sì |
| Prezzo per pezzo, da 1 a 1.000.000 | Sì | Sì |
| Che cosa tiene bloccato | Gli oggetti veri, con numero, creatore e spell | I Gold |
| Quantità | Fino a 999 per i materiali, 1 per il resto | Come per la vendita |
| Fee sulla vendita | Fissata quando si mette l'ordine | Nessuna: la paga chi consegna |
| Chi viene servito prima | Prezzo più basso, poi il più vecchio | Prezzo più alto, poi il più vecchio |

Il prezzo di un ordine non si modifica. Si annulla e se ne mette un altro, così nessuno
compra a un prezzo cambiato un attimo prima.

### Un acquisto, passo per passo

```mermaid
sequenceDiagram
    participant C as Compratore
    participant S as Server
    participant V as Venditore
    participant D as Database
    C->>S: 15 metalli, al massimo 125 Gold
    S->>S: Controlla distanza, vita e Gold
    S->>S: Prende gli ordini dal prezzo più basso
    S-->>C: Oggetti nella borsa, Gold spesi
    S-->>V: Venduti 15 metalli, Gold meno la fee
    S->>D: Tutto in un'unica operazione
```

*   La richiesta contiene il totale massimo che il compratore ha visto e confermato. Se i
    prezzi sono saliti, il server consegna solo ciò che rientra in quella somma.
*   Per un esemplare la richiesta contiene il numero dell'ordine. Se è già stato venduto,
    arriva un avviso e non cambia niente.
*   Ciò che non entra nella borsa va nei Ritiri.
*   I propri ordini si saltano, così non si compra da sé stessi.
*   **Vendi subito** e gli ordini che ne incontrano un altro seguono la stessa strada. Una
    sola funzione conclude tutte le vendite, quindi le regole non possono divergere.

### Pagare chi non è collegato

Un venditore può trovarsi in tre situazioni:

| Situazione | Dove arrivano i Gold |
|---|---|
| È nel mondo | Al personaggio in memoria |
| Sta entrando o uscendo | Al personaggio, prima che venga letto o salvato di nuovo |
| È scollegato | Direttamente nel database, insieme al resto della vendita |

La seconda riga è la più delicata: un salvataggio partito prima del pagamento potrebbe
cancellarlo. Il server ha già un segno per i personaggi letti mentre cambiavano, e li
rilegge. Lo stesso segno copre anche i pagamenti.

### Finestra

```
┌ Mercato · Mercante del centro ──────────────── 1.240 Gold ─┐
│ [Compra] [Vendi] [Ordina] [I miei ordini] [Ritiri 2]       │
│ Cerca [__________]  Tipo [Tutti ▾]  Tier [Tutti ▾]         │
├──────────────────────────────┬─────────────────────────────┤
│ Oggetto       Da    Offerta  │ Metallo, tier 1             │
│ Legno 1        5         4   │ In vendita    Offerte       │
│ Metallo 1  ◄   8         7   │ 10 a  8       20 a  7       │
│ Spada 2      420       390   │ 20 a  9        5 a  6       │
│ Arco 2       510         –   │ Ultimo prezzo pagato: 8     │
│                            ▲ │                             │
│                            █ │ Quantità [ 15 ]             │
│                            ░ │ Totale             125      │
│                            ▼ │ [Compra subito]             │
└──────────────────────────────┴─────────────────────────────┘
```

Il mercato lo riempiono solo i giocatori, quindi ogni scheda parte da ciò che esiste
davvero:

*   **Compra** mostra solo gli oggetti che un'altra persona ha messo in vendita. Se nessuno
    vende niente, è vuota. I propri ordini non ci sono: stanno in **I miei ordini**.
*   **Vendi** mostra la propria borsa, a caselle come nell'inventario. Si clicca un oggetto
    e poi si sceglie fra **Vendi subito**, a chi offre già un prezzo, e **Ordine di
    vendita**, al prezzo che si vuole. Solo dopo la scelta compaiono fee, **Riceverai** e
    la conferma. Gli oggetti non vendibili sono spenti.
*   **Ordina** è l'unica con l'elenco completo degli oggetti, e serve solo a mettere un
    ordine di acquisto. Senza, nessuno potrebbe chiedere ciò che non è ancora in vendita.

Negli elenchi:

*   A sinistra una riga per tipo di oggetto. Il client conosce già tutti gli oggetti e
    chiede al server solo i prezzi, quindi cercare e filtrare è immediato.
*   **Tipo** e **Tier** sono pulsanti: ogni clic passa al valore seguente.
*   Per armi, vestiti e attrezzi a destra compare la lista degli esemplari, 50 alla volta.
*   Se gli ordini dell'oggetto aperto cambiano, il server manda i nuovi, al massimo due
    volte al secondo.

### Rete

*   Gli ordini non si inviano a tutti: ognuno riceve solo ciò che sta guardando.
*   Prezzi, quantità e fee si ricalcolano sul server. Il client li mostra soltanto.
*   Un client può fare al massimo 10 richieste al secondo. Quelle in più si scartano.
*   Il segno "sta usando questo NPC" funziona come quello della cassa e dell'artigiano: si
    apre entro 1,8 caselle, si chiude oltre 4.

### Dati salvati

```mermaid
erDiagram
    CHARACTERS ||--o{ MARKET_ORDERS : "mette"
    CHARACTERS ||--o{ ITEMS : "possiede o ritira"
    SACKS ||--o{ ITEMS : "contiene"
    MARKET_ORDERS ||--o{ ITEMS : "tiene bloccati"
    MARKET_ORDERS {
        bigint id
        text market
        bigint owner
        text side
        text kind
        int price
        int quantity
        bigint locked_gold
        int fee_rate
        bigint sold_value
        bigint fees_paid
        timestamp created_at
    }
    TRADES {
        text market
        text kind
        int quantity
        int price
        bigint buyer
        bigint seller
        bigint fees
        timestamp at
    }
```

*   Un oggetto sta in un posto solo: borsa, addosso, sacchetta, ordine o Ritiri. Lo
    controlla anche il database.
*   Il numero di un ordine cresce sempre, quindi dice anche quale è arrivato prima.
*   I materiali nei Ritiri e negli ordini restano mucchi da 99, come nella borsa.
*   `trades` dà l'ultimo prezzo pagato e permette di ricostruire una vendita contestata.
*   `gold_totals`, creata con il loot, registra i Gold creati all'inizio e dai nemici, e
    quelli tolti da fee, stalliere e sacchette scadute. La prova del server fermato a metà
    confronta la somma con questi numeri.

### Fee e arrotondamento

La percentuale totale è quella del mercato più quella dell'NPC usato da chi vende. I conti
si fanno con numeri interi e si arrotonda per eccesso.

*   **Vendi subito:** la fee si calcola una volta sul totale consegnato, anche se finisce a
    più compratori.
*   **Ordine di vendita:** si calcola su tutto ciò che l'ordine ha venduto finora, e si
    toglie quanto è già stato pagato. Così l'arrotondamento pesa una volta sola. Altrimenti
    chi compra un legno alla volta farebbe perdere al venditore 1 Gold per ogni pezzo.

La fee per mettere un ordine è il campo `order_fee` della scheda del mercato. Si calcola
sul valore che resta in attesa e si arrotonda per eccesso, quindi costa almeno 1 Gold.

La scadenza conta i giorni reali, anche a server spento. Il server controlla gli ordini
scaduti all'avvio e poi una volta al minuto.

### Punti deboli accettati

*   **Account finti.** Per ora non si fa niente: giocano poche persone. Va deciso prima di
    aprire il gioco a tutti, altrimenti chi crea molti account ha Gold senza limiti.
*   **Chi mette un ordine di vendita paga due volte**, prima per metterlo e poi quando
    vende. I venditori alzeranno un po' i prezzi per recuperare.
*   **Le vendite minuscole non rendono.** Vendere un solo pezzo a 1 Gold lascia zero, perché
    la fee arrotondata è 1 Gold. La finestra lo mostra prima della conferma.
*   **Il server è uno solo.** Tenere gli ordini in memoria va bene finché un solo programma
    gestisce tutto il mondo. Con più server per lo stesso mondo il mercato andrebbe
    spostato.
*   **Il Mercato nero può restare vuoto.** È uguale al Mercato tranne che nelle fee, quindi
    chi vende va dove c'è già gente. Per ora serve a provare due mercati separati. Quando
    ci saranno più giocatori si può dargli una regola propria.
*   **Mercato quasi vuoto all'inizio.** Nessun NPC mette ordini per conto del gioco, quindi
    i prezzi nascono solo dai giocatori. Fa eccezione il cavallo: lo stalliere lo vende
    sempre a 200 Gold, e al mercato nessuno lo pagherà di più.

## Alternatives Considered

### Che cos'è il Mercato nero

| Alternativa | Pro | Contro |
|---|---|---|
| Un mercato fuori dalla città, senza fee | Un motivo forte per rischiare il viaggio | Chi compra può trovare qualcuno che lo aspetta |
| Un NPC che compra per conto del gioco | C'è sempre un compratore, e gli oggetti tornano nel bottino | Crea Gold e ha bisogno di un sistema suo per i prezzi |

**Scartate per ora:** l'autore vuole un secondo mercato in città. Restano due modi per
dargli una regola propria in futuro.

### Chi paga la fee di una vendita

| Alternativa | Pro | Contro |
|---|---|---|
| Chi conclude sul momento | Ognuno paga una volta sola | Comprare subito costa di più del prezzo scritto |
| Chi compra | Il venditore riceve sempre il prezzo intero | Chi mette un ordine di acquisto blocca anche la fee |

**Scartate:** con la fee a carico di chi vende, il prezzo che si vede è quello che si paga.

### Mercato come cassaforte

*   **Ordini gratuiti e senza scadenza:** semplici, ma riempiono il mercato di prezzi
    assurdi. Scartata, perché per conservare c'è il Deposito.
*   **Scadenza dopo 7 giorni:** libera il mercato prima, ma chi gioca una volta alla
    settimana troverebbe sempre gli ordini scaduti. Scelti 30 giorni.

### Account finti

*   **Mercato chiuso ai nuovi per 2 ore di gioco**, con oggetti iniziali non vendibili:
    ogni account finto costa tempo, ma aspettano anche gli onesti.
*   **Un account per ogni email verificata:** protegge tutto il gioco, ma bisogna costruire
    l'invio delle email e conservare un dato personale.

**Rimandate:** per ora giocano poche persone e il problema non c'è.

### Gli ordini solo nel database

Ogni acquisto si deciderebbe con una richiesta al database, senza tenere gli ordini in
memoria.

*   **Pro:** più server potrebbero usare lo stesso mercato.
*   **Contro:** la borsa del compratore resta in memoria. Andrebbe bloccata mentre il
    database risponde, e ogni caso di risposta persa sarebbe da gestire.
*   **Scartata:** c'è un server solo, e in memoria due acquisti non possono incrociarsi.

## Detailed Implementation

Si realizza dopo la prima consegna del [loot](loot.md), che porta Gold e
salvataggio in un'unica operazione. Il mercato non aspetta il full loot.

### Schede

| File | Azione | Perché |
|---|---|---|
| `crates/macros/src/lib.rs` | Modificare | Attributo `#[market]`, `opens` negli NPC, `tradable` negli oggetti |
| `crates/content/build.rs` | Modificare | Elenco dei mercati, creato dai file come per oggetti e NPC |
| `crates/content/src/definition/market.rs` | Creare | Nome e fee di un mercato, con i controlli: percentuali tra 0 e 50 |
| `crates/content/src/definition/npc.rs`, `item.rs` | Modificare | Significato di `opens` e `tradable`. Un oggetto `bound` non può essere vendibile |
| `crates/content/src/markets/market.rs`, `black_market.rs` | Creare | I due mercati iniziali |
| `crates/content/src/npcs/`, tre file | Creare | Mercante al centro, mercante vicino alla porta sud, mercante del Mercato nero |

### Regole

Le regole del mercato non conoscono database, rete o finestre. Così si provano da sole,
con migliaia di ordini in pochi istanti.

| File | Azione | Perché |
|---|---|---|
| `crates/rules/src/market/book.rs` | Creare | Ordini di un mercato, già in fila per prezzo e poi per età |
| `crates/rules/src/market/fees.rs` | Creare | Tutti i conti di fee e arrotondamento, in un posto solo. Li usa anche il client per mostrare quanto si riceverà |
| `crates/rules/src/market/trade.rs` | Creare | L'unica funzione che conclude una vendita. Compra subito, vendi subito, ordini che si incontrano, annullamento, scadenza, Ritiri |
| `crates/rules/src/market/mod.rs` | Creare | Segno "è al mercato", richieste, risposte, controlli su distanza e quantità |
| `crates/rules/src/actors/player/mod.rs`, `orders.rs` | Modificare | Parlare con un mercante apre il suo mercato |
| `crates/rules/src/battle/people.rs` | Modificare | Entrare in battaglia chiude la finestra |
| `crates/rules/src/world/city.rs` | Modificare | Posti dei tre mercanti. Cambia `PROTOCOL` |
| `crates/rules/src/config.rs` | Modificare | Durata di 30 giorni, 20 posti, 999 pezzi, prezzo massimo |
| `crates/rules/src/net.rs` | Modificare | Messaggi del mercato, inviati solo a chi sta guardando |

### Server

| File | Azione | Perché |
|---|---|---|
| `crates/server/migrations/`, un file `market.sql` | Creare | Tabelle `market_orders` e `trades`. Un oggetto può stare in un ordine o nei Ritiri |
| `crates/server/src/market.rs` | Creare | Legge gli ordini all'avvio, toglie quelli scaduti, paga chi non è collegato, limita le richieste a 10 al secondo |
| `crates/server/src/storage.rs` | Modificare | Ordini, vendite e pagamenti entrano nella stessa scrittura di personaggi e sacchette. Un pagamento a chi è scollegato si somma ai suoi Gold, non li sostituisce |
| `crates/server/src/records.rs` | Modificare | Raccoglie anche gli ordini cambiati. Un personaggio pagato mentre viene letto si rilegge |
| `crates/server/src/people.rs` | Modificare | Chi sta entrando riceve i Gold prima di comparire |
| `crates/server/src/door.rs` | Modificare | Nessuno entra prima che gli ordini siano stati letti |

### Client

| File | Azione | Perché |
|---|---|---|
| `crates/client/src/ui/market/mod.rs` | Creare | Finestra, schede in alto, apertura e chiusura |
| `crates/client/src/ui/market/list.rs` | Creare | Elenco degli oggetti con ricerca e filtri |
| `crates/client/src/ui/market/bag.rs` | Creare | La borsa di chi vende |
| `crates/client/src/ui/market/detail.rs` | Creare | Prezzi, quantità, conti e pulsanti di acquisto e vendita |
| `crates/client/src/ui/market/orders.rs` | Creare | I miei ordini e Ritiri |
| `crates/client/src/ui/settings.rs`, `input.rs` | Modificare | Esc e clic sui mercanti. Avviso quando si vende qualcosa |
| `crates/client/src/ui/item_card.rs` | Modificare | La scheda dice "Non si può vendere" |
| `tools/atlas/src/characters.rs`, `city.rs` | Modificare | Tre mercanti e i loro banchi |

### Prove

| File | Che cosa controlla |
|---|---|
| `crates/rules/tests/market.rs`, nuovo | CUJ da 1 a 6 e 8, fee e arrotondamento, propri ordini saltati, 20 posti, scadenza. Con vendite a caso, oggetti e Gold restano sempre lo stesso numero |
| `crates/server/tests/market.rs`, nuovo | CUJ 7: il database fermato dopo ogni scrittura. Pagamento a chi è scollegato, a chi sta entrando e a chi sta uscendo |
| `crates/client/tests/online/market.rs`, nuovo | Due persone comprano lo stesso esemplare. Una richiesta falsa da lontano o con prezzo sbagliato viene rifiutata |
| `crates/client/tests/interface.rs` | Ricerca, conferma, conti mostrati uguali a quelli del server |
| `apps/client/examples/benchmark.rs` | 10.000 ordini aperti, 20 persone che combattono e 20 che comprano |

### Documenti

`content.md` spiega `#[market]`, `opens` e `tradable`. `city.md` toglie il mercato dalle cose
non previste e nomina i mercanti. `mounts.md` dice che le cavalcature si possono vendere.
`multiplayer.md` aggiunge gli ordini a ciò che si salva.
