# Cavalcature

*   **Author:** Alessandro Bruno
*   **Status:** Approved
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Il giocatore può equipaggiare un animale, chiamarlo con A e cavalcarlo. In sella
è più veloce e i colpi li prende l'animale. Quando smonta, l'animale resta dov'è:
finché il giocatore non si allontana troppo, risalire è rapido. Se si allontana,
l'animale scompare e per richiamarlo serve più tempo.

Le prime cavalcature sono tre: un cavallo per tutti, un lupo per viaggiare e un
piccolo drago per combattere. Solo il drago ha spell proprie.

## The Problem

1.  **Gli spostamenti sono lunghi e sempre uguali.** Tutti camminano a 4 caselle
    al secondo e attraversare la mappa richiede circa 3 minuti. L'unico aiuto è
    la spell Scatto, che dura 3 secondi.
2.  **Manca una scelta prima di partire.** L'equipaggiamento decide come si
    combatte, ma non come si viaggia.
3.  **I premi rari sono pochi.** La Lancia del drago è l'unico oggetto che si
    trova solo nella cassa di Vharok.

Una cavalcatura crea a sua volta due rischi, che guidano le regole qui sotto:

*   **Fuga garantita.** Chi è molto più veloce degli altri evita ogni scontro.
    Per questo la cavalcatura ha una vita propria, che finisce.
*   **Un animale migliore di tutti.** Il drago porta tre spell in più. Se fosse
    anche il più veloce, nessuno userebbe gli altri due. Per questo è il più
    lento da chiamare e da cavalcare.

## Goals

### Chiamare, salire, smontare

*   Un quinto posto nell'inventario, "Cavalcatura". Come il resto
    dell'equipaggiamento, non si cambia durante un combattimento.
*   A chiama l'animale equipaggiato. Il giocatore resta fermo per il tempo di
    attesa, poi si trova in sella:

    | Situazione | Cavallo e lupo | Cucciolo di Vharok |
    |---|---|---|
    | Animale lontano o scomparso | 3 secondi | 5 secondi |
    | Animale ancora a terra, con il giocatore nel suo cerchio | 1 secondo | 1 secondo |

*   L'attesa si vede sullo schermo. Si annulla se il giocatore si muove, lancia
    una spell, viene colpito o preme di nuovo A.
*   In sella, A fa smontare subito.
*   L'animale lasciato a terra resta fermo e non segue il giocatore. Un cerchio
    di 8 caselle, visibile solo al proprietario, mostra fin dove si può andare.
    Appena il giocatore esce, l'animale scompare.
*   Dentro il cerchio si risale anche con un clic sinistro sull'animale, che vale
    come A. Un altro clic durante l'attesa non la annulla. Un'icona sopra
    l'animale, visibile solo al proprietario e uguale per tutte le cavalcature,
    mostra un ferro di cavallo e un mouse: ha il bordo dorato sotto il mouse ed è
    grigia quando non si può salire.

### In combattimento

*   Durante un combattimento non si può né chiamare l'animale né risalire, anche
    se è vivo e dentro il cerchio. Il combattimento finisce dopo 10 secondi senza
    dare né ricevere colpi, e ogni nuovo colpo fa ripartire il conto.
*   Il tasto A mostra i secondi che mancano.
*   Smontare è sempre possibile. Chi è già in sella ci resta, finché l'animale è
    vivo.
*   La regola è la stessa ovunque, anche sull'isola di "Cattura i punti".
*   In sella non si conquistano le torri dell'isola e non si difendono: chi è in
    sella nel cerchio di una torre non conta. Per contare deve smontare.

### In sella

*   I danni colpiscono l'animale e non il giocatore. Rallentamenti e stordimenti
    valgono anche in sella.
*   L'animale ha una barra della vita distinta, visibile a tutti. A zero
    scompare e il giocatore si ritrova a piedi, senza altri danni. Il danno in
    eccesso si perde.
*   La vita dell'animale torna da sola fuori dal combattimento. Farlo scomparire
    e richiamarlo non la riempie.
*   Se l'animale muore, la chiamata successiva lo riporta con la vita piena.
*   Le spell di arma, elmo, armatura e scarpe non si possono lanciare, come se
    non ci fosse niente di equipaggiato. Per usarle bisogna prima smontare.
*   La barra in basso mostra solo A, con "Smonta". In sella al cucciolo mostra
    anche le sue Q, W ed E.
*   Cliccare un nemico in sella al cucciolo lo attacca con la sua Q. Con cavallo e
    lupo il giocatore lo raggiunge soltanto.
*   Vita, potenza e velocità date dall'equipaggiamento restano attive.

### Le tre cavalcature

| Nome | Velocità | Vita | Spell | Dove si trova |
|---|---|---|---|---|
| Cavallo | +70% | 300 | - | Lo riceve ogni personaggio, anche quelli già creati |
| Lupo di brina | +100% | 150 | - | Lasciato di rado dai nemici piccoli |
| Cucciolo di Vharok | +50% | 500 | Q, W, E | Di rado nella cassa di Vharok, quella che si apre alla sua morte |

Chi muore fuori da una battaglia perde anche la cavalcatura, come il resto
dell'equipaggiamento: vedi [loot.md](loot.md). Il cavallo si ricompra in città da
Tullio, lo stalliere, per 200 Gold.

Le spell del cucciolo sono nuove, con ricariche separate da quelle delle armi:

| Tasto | Nome | Effetto |
|---|---|---|
| Q | Artigliata del cucciolo | Danni in un cono corto davanti |
| W | Colpo d'ala | Pochi danni in un cono e rallentamento |
| E | Fiammata | Quattro ondate di fuoco in un cono, con circa metà dei danni del Soffio di fuoco |

*   I danni usano la potenza del giocatore.
*   W ed E consumano mana, la Q è gratuita, come per le armi.
*   Le ricariche continuano anche dopo essere smontati.

### Per tutti

*   Le regole sono le stesse in solitaria e online, e online le decide il server.
*   Gli altri giocatori vedono l'animale, sia cavalcato sia a terra.
*   Ogni cavalcatura è animata nelle cinque direzioni, con il personaggio seduto
    in sella.
*   Il gioco resta sopra i 60 fotogrammi al secondo di media con 20 persone in
    sella sullo schermo, a 1920x1080 sul Mac M1.

## Non-Goals

*   **Colpire l'animale a terra.** Senza cavaliere non è un bersaglio e non
    blocca il passaggio.
*   **Animali che seguono o combattono da soli.** Agiscono solo quando il
    giocatore li cavalca.
*   **Volare.** Il cucciolo cammina, e muri e dislivelli lo fermano come tutti.
*   **Livelli, cibo e aspetti alternativi.** Tra giocatori le cavalcature si vendono al
    [mercato](mercato.md), come gli altri oggetti.
*   **Spell per cavallo e lupo.** Il sistema le permette, ma per ora non ne hanno.
*   **Più spazio nella borsa** grazie all'animale.

## Open Questions

Nessuna.

## Critical User Journeys (CUJs)

### CUJ 1: viaggiare

*   **Given**: un giocatore a piedi nei Prati di Brina, con il cavallo
    equipaggiato e non ancora chiamato.
*   **When**: preme A e resta fermo 3 secondi, poi clicca lontano.
*   **Then**: è in sella e si muove del 70% più veloce. Gli altri lo vedono a
    cavallo.

### CUJ 2: smontare e risalire

*   **Given**: un giocatore in sella, fuori dal combattimento, che vuole
    esplorare un angolo a piedi.
*   **When**: preme A, si allontana di 5 caselle e preme di nuovo A.
*   **Then**: il cavallo è rimasto a terra dentro il cerchio e il giocatore sale
    in 1 secondo. Se si fosse allontanato di 9 caselle, il cavallo sarebbe
    scomparso e la chiamata avrebbe richiesto 3 secondi.

### CUJ 3: essere inseguiti

*   **Given**: un giocatore in sella al cavallo, con 1000 di vita, inseguito da
    un avversario.
*   **When**: il cavallo subisce 300 danni.
*   **Then**: il cavallo scompare e il giocatore è a piedi, ancora con 1000 di
    vita. Può richiamarlo solo dopo 10 secondi senza dare né ricevere colpi, poi
    aspetta i 3 secondi della chiamata.

### CUJ 4: combattere con il cucciolo

*   **Given**: un giocatore in sella al cucciolo di Vharok, con la Lancia del
    drago in mano.
*   **When**: lancia la Fiammata con E, preme A per smontare e lancia il Soffio
    di fuoco della lancia, sempre con E.
*   **Then**: partono entrambe, perché hanno ricariche separate. Il cucciolo
    resta a terra, ma il giocatore può risalire solo dopo 10 secondi senza dare
    né ricevere colpi.

--------------------------------------------------------------------------------

## Technical Plan (Architecture)

Il piano parte dal codice pubblicato (`79f03b1`), che contiene già il mana, lo
zoom e i riquadri con vita e nome in alto a sinistra.

### Struttura generale

Una cavalcatura è un **oggetto**, come un'arma. Finché è cavalcata è un
**componente del giocatore**. Quando resta a terra diventa un'**entità
separata**, senza vita e senza fazione: per questo nessuna spell può colpirla.

```mermaid
stateDiagram-v2
    state "A piedi, animale assente" as Away
    state "Chiamata in corso" as Calling
    state "In sella" as Riding
    state "A piedi, animale nel cerchio" as Near
    Away --> Calling: "A (3 o 5 secondi)"
    Near --> Calling: "A (1 secondo)"
    Calling --> Riding: "attesa finita"
    Calling --> Away: "annullata, animale assente"
    Calling --> Near: "annullata, animale nel cerchio"
    Riding --> Near: "A"
    Riding --> Away: "vita dell'animale a zero"
    Near --> Away: "giocatore oltre 8 caselle"
```

Le regole stanno in un modulo nuovo, `crates/rules/src/mounts.rs`. Girano sul
server oppure, in solitaria, sul computer del giocatore, come tutte le altre.

### Dati

**Contenuti** (`crates/content`):

*   `Slot` riceve il quinto valore `Mount`, salvato con la chiave `mount`.
*   `ItemDef` riceve `mount: Option<MountDef>`, con velocità, vita e secondi di
    chiamata. La compilazione si ferma se un oggetto del posto `Mount` non ce
    l'ha, o se ce l'ha un oggetto di un altro posto.
*   `ItemSpells` riceve il valore `None`. Una cavalcatura dichiara zero spell
    oppure tre, che diventano Q, W ed E.

```text
#[item(key = "vharok_cub", name = "Cucciolo di Vharok", slot = Mount,
       mount = steed(speed 0.5, health 500, call 5),
       spells = [CubClaw, WingBeat, Flame])]
```

**Stato durante il gioco:**

| Componente | Dove | Contenuto | Chi lo riceve |
|---|---|---|---|
| `Riding` | Giocatore | Quale animale e la sua vita | Tutti |
| `Calling` | Giocatore | Secondi passati e secondi necessari | Solo il proprietario |
| `Near` | Giocatore | Punto in cui è rimasto l'animale | Solo il proprietario |
| `Wounds` | Giocatore | Vita di ogni tipo di animale quando non è cavalcato | Nessuno, solo server |
| `Parked` | Entità a terra | Quale animale | Tutti |
| `Master` | Entità a terra | Il suo proprietario | Nessuno, solo server |

*   `Wounds` conta per tipo di animale, come le ricariche contano per spell:
    scambiare cavallo e lupo non cura nessuno dei due.
*   La vita dell'animale non si salva nel database. Chi esce dal gioco rientra a
    piedi e con l'animale sano.

### Dal tasto A alla sella

```mermaid
sequenceDiagram
    participant G as Gioco
    participant S as Server
    participant A as Altri giocatori
    G->>S: "PlayerCommand::Mount"
    S->>S: "controlla oggetto, combattimento, stordimento"
    S->>G: "Calling"
    Note over G,S: "l'attesa scorre su entrambi"
    S->>S: "attesa finita: toglie Parked, aggiunge Riding"
    S->>G: "Riding"
    S->>A: "Riding"
```

*   Un solo comando, `Mount`, vale per tutti i casi: in sella smonta, durante la
    chiamata la annulla, altrimenti la comincia. Il server decide quale.
*   La chiamata si annulla con un nuovo clic, una spell o S, e quando il
    giocatore entra in combattimento, viene stordito o muore. Tenere premuto il
    tasto destro non la annulla, come già succede per le spell.
*   A ogni passo un controllo unico toglie l'animale a terra se il proprietario è
    lontano più di 8 caselle, è morto, è uscito o ha cambiato cavalcatura. Copre
    quindi anche l'ingresso in battaglia e il ritorno al punto di partenza, che
    spostano il giocatore.
*   Smontare durante una spell del cucciolo non ancora partita la annulla senza
    ricarica. Le ondate già partite continuano.

### La regola dei 10 secondi

Oggi `InCombat` dice solo se si è in combattimento: i secondi restano sul
server. Il gioco però deve mostrarli sul tasto A. `InCombat` conterrà quindi i
secondi rimasti e sostituirà il conto che oggi sta in `Fight`. Come per le
ricariche, il server li invia a ogni colpo e poi ogni computer li fa scorrere da
solo.

Vale il conto che il gioco usa già per equipaggiamento e vita: non nasce un
secondo tipo di combattimento.

### Danni e cure

*   `run_spells` è l'unico punto in cui un personaggio perde vita. Lì, se il
    bersaglio ha `Riding`, il danno va all'animale.
*   Protezioni e malus del giocatore cambiano anche il danno all'animale.
*   Subito dopo le spell, un animale a zero viene tolto. Il danno in eccesso si
    perde.
*   Le cure vanno al giocatore, non all'animale.
*   Fuori dal combattimento l'animale recupera il 3% al secondo, come il
    giocatore.
*   In battaglia, i danni agli animali contano nella classifica.

### Torri

`hold_towers` conta le persone nel cerchio di ogni torre. Chi ha `Riding` viene
escluso dal conto, come già succede a chi ha perso la connessione. Non conquista,
non blocca la conquista degli avversari e non riceve il punto in classifica.
Quando entra nel cerchio, legge "Smonta per conquistare la torre".

### Velocità e spell in sella

*   `Inventory::stats` riceve anche l'informazione "in sella" e aggiunge la
    velocità dell'animale: il cavallo porta da 4 a 6,8 caselle al secondo, il
    cucciolo a 6 e il lupo a 8, prima dei bonus delle scarpe.
*   `Inventory::spell` e `Inventory::knows` ricevono la stessa informazione. In
    sella Q, W ed E vengono dall'animale, mentre R, D ed F sono vuoti. I punti
    del codice che le chiamano vanno aggiornati tutti, altrimenti il progetto non
    compila: nessuno può dimenticare la regola.
*   Attaccare un nemico con cavallo o lupo lo segue fino a portata di mano.
    L'ordine resta attivo: smontando lì accanto il giocatore comincia a colpire.

### Salvataggi

*   Una modifica del database, `0002_horses.sql`, dà un cavallo già equipaggiato
    a ogni personaggio esistente. Viene eseguita una volta sola, all'avvio del
    server. I personaggi nuovi lo ricevono con l'equipaggiamento iniziale.
*   Le tabelle non cambiano: il posto è già salvato come testo.
*   **Tornare alla versione precedente** richiede di cancellare prima tutte le
    cavalcature dal database, perché il vecchio server rifiuta i personaggi con
    oggetti che non conosce.

### Dove si trovano

| Cavalcatura | Regola |
|---|---|
| Lupo di brina | 1% per ogni nemico piccolo ucciso, scritto nella scheda di ciascuno. È nella [sacchetta](loot.md) che lascia |
| Cucciolo di Vharok | 10% a ogni apertura della cassa, in un posto in più rispetto a lancia e due pezzi |

La cassa resta condivisa: il cucciolo va a chi lo prende per primo.

### Schermo

*   **Barra delle spell:** un riquadro A a sinistra di Q. Mostra l'icona
    dell'animale, i secondi di combattimento rimasti e, in sella, "Smonta". Sopra
    la barra compare l'avanzamento della chiamata.
*   **In sella** i riquadri senza spell spariscono.
*   **Vita dell'animale:** una seconda barra sopra il personaggio e una nel
    riquadro in alto a sinistra, sia proprio sia di chi è selezionato.
*   **Cerchio:** disegnato con lo stesso sistema delle aree delle spell, attorno
    al punto indicato da `Near`.
*   **Inventario:** il quinto posto, e una scheda con velocità, vita e tempo di
    chiamata.

### Grafica

`tools/atlas` disegna **animale e cavaliere nello stesso fotogramma**: prima la
parte dietro dell'animale, poi il giocatore seduto, poi la parte davanti. È
possibile perché oggi tutti i giocatori hanno lo stesso aspetto: cambia solo
l'arma in mano, che in sella non si vede.

| Soggetto | Fotogrammi per ciascuna delle 5 direzioni |
|---|---|
| Animale da solo, a terra | 6 |
| Con cavaliere: fermo, corsa, colpito | 6 + 8 + 2 |
| Solo cucciolo con cavaliere: Q, W, E | 7 + 7 + 9 |

In totale sono 445 fotogrammi, in una quinta immagine `mounts.png`.

Sullo schermo il personaggio in sella resta un solo sprite, che cambia immagine.
Venti persone in sella costano quindi quanto venti persone a piedi.

**Limite di questa scelta:** se un giorno le armature si vedranno addosso,
serviranno fotogrammi in sella per ogni armatura, oppure il cavaliere andrà
separato dall'animale.

### Rischi

| Rischio | Come si affronta |
|---|---|
| Il lupo, al doppio della velocità, scappa da tutti | Ha 150 di vita e in combattimento non si richiama. Se non basta si cambia un numero |
| L'animale aggiunge vita in battaglia | Una sola volta per scontro, e in sella non si usano le spell dell'arma |
| I fotogrammi sono la parte più lunga del lavoro | Prima il cavallo completo e giocabile, poi lupo e cucciolo |

## Alternatives Considered

### Regole di gioco

#### Colpi in sella: cadere al primo colpo

*   **Pros**: è la regola più semplice. Non serve una seconda barra della vita.
*   **Cons**: il cucciolo non potrebbe quasi mai usare le sue spell.
*   **Reason for Rejection**: scartata dall'autore, che ha scelto una vita propria
    per l'animale.

#### Colpi in sella: danni al giocatore, che resta in sella

*   **Pros**: i danni funzionano già così.
*   **Cons**: chi è in sella è più veloce e niente lo ferma, quindi scappa quasi
    sempre.
*   **Reason for Rejection**: scartata dall'autore, per lo stesso motivo.

#### Spell dell'equipaggiamento: lanciarle fa smontare

*   **Pros**: si passa dal viaggio al combattimento con un solo tasto.
*   **Cons**: sul cucciolo Q, W ed E sarebbero ambigue, perché esistono sia
    sull'animale sia sull'arma.
*   **Reason for Rejection**: scartata dall'autore. In sella le spell
    dell'equipaggiamento non esistono. **Prezzo della scelta:** chi viene stordito
    in sella non può usare Purificazione.

#### Richiamo dopo la morte: subito, oppure dopo 30 secondi fissi

*   **Pros**: subito è la regola più semplice. Con un tempo fisso nessuno può
    allungare l'attesa.
*   **Cons**: subito, la vita dell'animale conterebbe poco. Con 30 secondi si
    aspetterebbe a lungo anche dopo uno scontro con un nemico piccolo.
*   **Reason for Rejection**: scartate dall'autore a favore dei 10 secondi senza
    colpi, estesi poi anche all'animale vivo. **Prezzo della scelta:** chi insegue
    può tenere a piedi l'avversario colpendolo ogni tanto.

#### "Cattura i punti": cavalcature vietate, o cucciolo senza spell

*   **Pros**: le squadre combattono con mezzi più simili.
*   **Cons**: l'isola avrebbe una regola propria da imparare.
*   **Reason for Rejection**: scartate dall'autore. Le cavalcature sono permesse,
    ma in sella non si conquistano le torri.

### Realizzazione

#### La chiamata come una spell

*   **Pros**: attesa, annullamento con un clic e invio agli altri giocatori
    esistono già.
*   **Cons**: una spell ha un tempo di lancio fisso, mentre qui dura 1, 3 o 5
    secondi. Un colpo non la interrompe, e se viene interrotta parte comunque la
    ricarica. Servirebbero tre eccezioni nel sistema usato da tutte le spell.
*   **Reason for Rejection**: un componente separato (`Calling`) è più piccolo
    delle eccezioni.

#### L'animale come personaggio, anche mentre è cavalcato

*   **Pros**: vita, velocità e spell dei personaggi varrebbero anche per lui. In
    futuro potrebbe seguire il giocatore o combattere.
*   **Cons**: due entità da tenere nello stesso punto, anche online. Ogni regola
    su bersagli, gruppi e squadre dovrebbe sapere che le due sono una sola. A
    terra, inoltre, si potrebbe colpire.
*   **Reason for Rejection**: seguire e combattere da soli sono fuori dagli
    obiettivi.

#### Cavaliere e animale in due immagini sovrapposte

*   **Pros**: meno fotogrammi per ogni nuovo animale. L'arma e, in futuro, le
    armature si vedrebbero anche in sella.
*   **Cons**: visto di fronte, il collo dell'animale copre il cavaliere, che a sua
    volta copre la schiena. Servirebbero quindi due strati per l'animale e uno per
    il cavaliere, da tenere allineati in ogni fotogramma.
*   **Reason for Rejection**: oggi tutti i giocatori hanno lo stesso aspetto, quindi
    il vantaggio non si vedrebbe. È la strada da riprendere se le armature
    diventeranno visibili.

#### Il cavallo dato dal server all'ingresso, senza modificare il database

*   **Pros**: tornare alla versione precedente sarebbe più semplice, perché
    riceverebbe il cavallo solo chi entra.
*   **Cons**: il server dovrebbe ricordare chi l'ha già ricevuto, altrimenti ne
    darebbe uno nuovo a ogni ingresso.
*   **Reason for Rejection**: la modifica del database viene eseguita una volta
    sola e non lascia codice da mantenere.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

### Valori della prima versione

**Cavalcature.** La velocità è una quota di quella di base, 4 caselle al secondo.

| Struct e `key` | Nome | Velocità | Vita | Chiamata | Spell |
|---|---|---|---|---|---|
| `Horse`, `horse` | Cavallo | 0,7 | 300 | 3 s | - |
| `FrostWolf`, `frost_wolf` | Lupo di brina | 1,0 | 150 | 3 s | - |
| `VharokCub`, `vharok_cub` | Cucciolo di Vharok | 0,5 | 500 | 5 s | `CubClaw`, `WingBeat`, `Flame` |

**Spell del cucciolo.** Tutte partono in una direzione.

| Struct e `key` | Nome | Ricarica | Lancio | Mana | Area | Effetto |
|---|---|---|---|---|---|---|
| `CubClaw`, `cub_claw` | Artigliata del cucciolo | 1,6 s | 0,2 s | 0 | Cono 2,6 caselle, 70° | 75 danni |
| `WingBeat`, `wing_beat` | Colpo d'ala | 10 s | 0,35 s | 15 | Cono 4 caselle, 100° | 80 danni e `Staggered` |
| `Flame`, `flame` | Fiammata | 20 s | 1 s | 25 | Cono 6 caselle, 55° | 4 ondate da 90 danni, una ogni 0,4 s |

*   `Staggered`, `staggered`, "Sbilanciato": velocità -35% per 2,5 secondi.
*   Per confronto, il Soffio di fuoco fa 4 ondate da 110 danni, che la Lancia del
    drago aumenta del 65%, arriva a 8 caselle e aggiunge Bruciatura.

**Valori comuni**, in `crates/rules/src/config.rs`:

| Costante | Valore |
|---|---|
| `MOUNT_RANGE`, raggio del cerchio | 8 caselle |
| `REMOUNT_TIME`, chiamata con l'animale nel cerchio | 1 s |
| `CUB_CHANCE` | 0,1 |

### Regole precise

Casi che il codice deve trattare in un modo solo:

*   **Il tasto A viene ignorato** senza cavalcatura equipaggiata, in
    combattimento, da stordito, da morto e durante il lancio di una spell. Il
    gioco spiega il motivo con un avviso. In sella vale sempre, tranne da morto.
*   **All'inizio della chiamata** il giocatore si ferma e perde l'ordine in corso.
*   **Smontando** l'ordine di attacco resta. L'animale compare dove si trova il
    giocatore, rivolto nella stessa direzione.
*   **Due A nello stesso passo** di un sessantesimo di secondo: conta solo il
    primo, perché lo stato cambia alla fine del passo.
*   **Fine della chiamata e colpo nello stesso passo:** vince il colpo.
*   **Più colpi nello stesso passo** in cui l'animale muore: li assorbe tutti lui.
*   **Morte del giocatore e ingresso in battaglia:** tolgono sella e chiamata, e
    riportano gli animali alla vita piena.
*   **Connessione persa:** la chiamata si annulla. Chi è in sella ci resta finché
    il personaggio lascia il mondo.

### Ordine di lavoro

Un ramo solo, `feat/mounts`, da `origin/main`. Ogni passo compila, passa i test e
diventa un commit.

1.  **Secondi di combattimento.** `InCombat` contiene il tempo rimasto. Nessuna
    differenza visibile.
2.  **Regole con il cavallo.** Posto, oggetto, comando A, chiamata, sella, vita,
    cerchio e torri, provate senza finestra. L'icona del cavallo serve già qui,
    altrimenti il progetto non compila.
3.  **Rete e database.** Componenti registrati e cavallo ai personaggi esistenti.
4.  **Schermo.** Tasto A, barre, cerchio, scheda e avvisi. In sella si vede
    ancora il giocatore a piedi.
5.  **Disegno del cavallo.** Da qui il cavallo è completo e si può provare.
6.  **Lupo**, con il disegno e la caduta dai nemici piccoli.
7.  **Cucciolo**, con disegno, spell, suoni e posto nella cassa.
8.  **Misure e documenti.**

### Target Files to Create/Modify

#### Contenuti: `crates/content`

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `src/definition/item.rs` | Modifica | `Slot::Mount`, `MountDef`, campo `mount` di `ItemDef`, `ItemSpells::None`. `check` rifiuta un posto `Mount` senza `MountDef` e il contrario |
| `src/definition/mod.rs` | Modifica | Rende pubblico `MountDef` |
| `src/prelude.rs` | Modifica | Funzione `steed(velocità, vita, chiamata)`, da usare dentro `#[item]` |
| `src/items/mounts/mod.rs` | Nuovo | Elenco dei tre file |
| `src/items/mounts/horse.rs` | Nuovo | Cavallo |
| `src/items/mounts/frost_wolf.rs` | Nuovo | Lupo di brina |
| `src/items/mounts/vharok_cub.rs` | Nuovo | Cucciolo di Vharok |
| `src/items/mod.rs` | Modifica | Riga `mod`. `PLATE` e `PIECES` restano uguali: lupo e cucciolo hanno un tiro proprio |
| `src/spells/cub/mod.rs` | Nuovo | Elenco dei tre file |
| `src/spells/cub/cub_claw.rs` | Nuovo | Artigliata del cucciolo |
| `src/spells/cub/wing_beat.rs` | Nuovo | Colpo d'ala |
| `src/spells/cub/flame.rs` | Nuovo | Fiammata |
| `src/spells/mod.rs` | Modifica | Riga `mod` |
| `src/statuses/debuffs.rs` | Modifica | `Staggered`, perché "Gelato" non spiega un colpo d'ala |
| `tests/published.rs` | Modifica | Tre oggetti in fondo all'elenco e quinto posto: da qui in poi le `key` non cambiano più |

`crates/macros` e `crates/content/build.rs` non cambiano: accettano già campi
nuovi e un elenco vuoto di spell.

#### Regole: `crates/rules`

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `src/mounts.rs` | Nuovo | Componenti, chiamata, salita, discesa, morte dell'animale, controllo del cerchio e `MountsPlugin` |
| `src/lib.rs` | Modifica | Aggiunge il modulo e il plugin |
| `src/config.rs` | Modifica | Le quattro costanti |
| `src/combat/fight.rs` | Modifica | `InCombat` contiene i secondi rimasti e sostituisce `Fight::peace`. `recover` cura anche gli animali. Nuovo sistema che fa scorrere i secondi sul computer del giocatore |
| `src/combat/cast/run.rs` | Modifica | Il danno a chi ha `Riding` va all'animale e resta contato in `Blow::lost` |
| `src/combat/mod.rs` | Modifica | Morte dell'animale e avanzamento della chiamata subito dopo `remember_blows`: così il colpo vince sulla chiamata |
| `src/items/inventory.rs` | Modifica | Cinque posti, cavallo nell'equipaggiamento iniziale. `spell`, `knows` e `stats` ricevono "in sella". `apply_equipment` controlla a ogni passo e scrive solo se il valore è diverso, perché anche salire e scendere cambiano la velocità |
| `src/items/chest.rs` | Modifica | Cucciolo nel quarto posto, con `CUB_CHANCE` |
| `src/actors/enemies.rs` | Modifica | `remove_dead` tira anche per il lupo, dopo il tiro delle piastre |
| `src/actors/player/mod.rs` | Modifica | Comando `PlayerCommand::Mount` e `Wounds` tra i componenti del giocatore |
| `src/actors/player/commands.rs` | Modifica | Esegue `Mount`. Annulla la chiamata con un clic, una spell, un attacco, un oggetto o S. Accetta solo le spell disponibili in sella |
| `src/actors/player/orders.rs` | Modifica | La Q giusta in sella. Senza Q il giocatore segue il bersaglio fino a `REACH` |
| `src/actors/player/queue.rs` | Modifica | Dimentica le spell in attesa che in sella non esistono |
| `src/actors/player/respawn.rs` | Modifica | La morte toglie sella e chiamata e azzera `Wounds` |
| `src/battle/people.rs` | Modifica | `renew` fa lo stesso entrando e uscendo dalla battaglia |
| `src/battle/towers.rs` | Modifica | Chi è in sella non conta nel cerchio e non riceve il punto |
| `src/net.rs` | Modifica | Registra `Riding`, `Parked`, `Calling` e `Near`. Gli ultimi due entrano tra i dati visibili solo al proprietario. Fa scorrere chiamata e combattimento su ogni computer |

#### Server: `crates/server`

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `migrations/0002_horses.sql` | Nuovo | Un cavallo equipaggiato per ogni personaggio, con la riga in `item_log` come ogni altro oggetto ottenuto |
| `src/people.rs` | Modifica | `set_aside` annulla la chiamata, perché nessuno comanda più il personaggio |

`src/storage.rs` non cambia: salva già qualsiasi posto e oggetto con la sua `key`.

#### Gioco: `crates/client`

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `src/lib.rs` | Modifica | Rende disponibile `mounts` agli altri moduli |
| `src/input.rs` | Modifica | Tasto A e avvisi. Area di clic più alta e larga per chi è in sella. R, D ed F in sella dicono "Smonta per usare le tue spell" |
| `src/ui/hud/mod.rs` | Modifica | Nuovi pezzi: riquadro A, barra dell'animale e avanzamento della chiamata |
| `src/ui/hud/layout.rs` | Modifica | Li mette sullo schermo |
| `src/ui/hud/update.rs` | Modifica | Icona, secondi e "Smonta" sul tasto A. In sella nasconde i riquadri senza spell |
| `src/ui/badges.rs` | Modifica | Barra dell'animale nel riquadro proprio e in quello di chi è selezionato |
| `src/ui/battle.rs` | Modifica | "Smonta per conquistare la torre" quando si è in sella nel cerchio |
| `src/ui/inventory/view.rs` | Modifica | Quinto posto e scheda con velocità, vita e tempo di chiamata |
| `src/render/atlas.rs` | Modifica | Quinta immagine `Sheet::Mounts`. La compilazione si ferma se una cavalcatura non ha i disegni |
| `src/render/frames.rs` | Generato | Scritto da `tools/atlas` |
| `src/render/names.rs` | Modifica | Nome più in alto per chi è in sella |
| `src/render/signals/mod.rs` | Modifica | Cerchio attorno all'animale, solo per il proprietario |
| `src/render/signals/warnings.rs` | Modifica | Colore del cerchio, diverso dai segnali di pericolo |
| `src/render/effects/spells.rs` | Modifica | La Fiammata esce dalla bocca del cucciolo |
| `src/render/effects/numbers.rs` | Modifica | Numeri dei danni all'altezza giusta in sella |
| `src/render/effects/ambient.rs` | Modifica | Sbuffo di polvere quando l'animale compare o scompare |
| `src/render/sprites/mod.rs` | Modifica | `height` tiene conto della sella. `Footstep` dice quale animale corre |
| `src/render/sprites/mounts.rs` | Nuovo | Disegna gli animali a terra |
| `src/render/sprites/dress.rs` | Modifica | Aggiunge la barra della vita dell'animale |
| `src/render/sprites/clips.rs` | Modifica | Intervalli dei movimenti in sella e delle tre spell |
| `src/render/sprites/animate.rs` | Modifica | In sella usa l'immagine delle cavalcature. Posizione della bocca del cucciolo |
| `src/render/sprites/attached.rs` | Modifica | In sella nasconde l'arma, sposta barre e stelle e allarga l'ombra |
| `src/audio/mix.rs` | Modifica | Suoni `Hoof` e `MountCall` |
| `src/audio/hear.rs` | Modifica | Suoni delle tre spell, passi dell'animale e chiamata riuscita |

#### Immagini e suoni

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `tools/atlas/src/mounts.rs` | Nuovo | Disegna i tre animali, da soli e con il cavaliere. Cella 176x144, piedi in (88, 100) |
| `tools/atlas/src/characters.rs` | Modifica | Posa seduta del giocatore, usata da `mounts.rs` |
| `tools/atlas/src/icons.rs` | Modifica | Icone di tre oggetti e tre spell |
| `tools/atlas/src/palette.rs` | Modifica | Colori del manto di cavallo e lupo |
| `tools/atlas/src/main.rs` | Modifica | Quinto foglio, funzione che trova i disegni di una cavalcatura e posizione della bocca del cucciolo |
| `tools/sounds/src/effects.rs` | Modifica | Zoccoli e chiamata |
| `tools/sounds/src/main.rs` | Modifica | Aggiunge i due suoni all'elenco |
| `art/prompts.md` | Modifica | Misure e ordine dei fotogrammi di `mounts.png` |
| `art/palette.png` | Generato | Tavolozza aggiornata |
| `apps/client/assets/atlas/mounts.png` | Generato | Animali e cavalieri |
| `apps/client/assets/atlas/effects.png` | Generato | Icone nuove |
| `apps/client/assets/sounds/hoof.wav` | Generato | Zoccoli |
| `apps/client/assets/sounds/mount_call.wav` | Generato | Chiamata riuscita |

Ordine dei fotogrammi di ogni cavalcatura, per ciascuna direzione:

| Intervallo | Movimento |
|---|---|
| 0-5 | Animale da solo, a terra |
| 6-11 | Con cavaliere, fermo |
| 12-19 | Con cavaliere, corsa |
| 20-21 | Con cavaliere, colpito |
| 22-28 | Solo cucciolo: Q |
| 29-35 | Solo cucciolo: W |
| 36-44 | Solo cucciolo: E |

#### Prove

| File | Azione | Cosa controlla |
|---|---|---|
| `crates/rules/tests/mounts.rs` | Nuovo | I casi elencati sotto |
| `crates/rules/tests/inventory.rs` | Modifica | Cinque posti e nuova firma di `spell` |
| `crates/rules/tests/dragon.rs` | Modifica | La cassa ha tre o quattro oggetti; nuova firma di `spell` |
| `crates/rules/tests/fight.rs` | Modifica | I secondi rimasti ripartono da 10 a ogni colpo |
| `crates/rules/tests/mana.rs`, `party.rs`, `battle.rs` | Modifica | Usano `InCombat` con i secondi. In `battle.rs` anche: chi è in sella non conquista, non difende e non blocca |
| `crates/client/tests/interface.rs` | Modifica | Tasto A, riquadri nascosti in sella e quinto posto nell'inventario |
| `crates/client/tests/online/network.rs` | Modifica | Aiuti per comandare e osservare una cavalcatura |
| `crates/client/tests/online/main.rs` | Modifica | Gli altri vedono `Riding` e l'animale a terra, ma non `Calling` e `Near` |
| `crates/client/tests/online/saves.rs` | Modifica | Un personaggio creato prima riceve un solo cavallo, anche dopo due riavvii |
| `crates/client/tests/online/crowd.rs` | Modifica | Carico del server con metà delle persone in sella |
| `crates/client/src/render/sprites/tests.rs` | Modifica | Le spell del cucciolo colpiscono nel fotogramma giusto |
| `apps/client/examples/snapshot.rs` | Modifica | Foto dei tre animali in cinque direzioni, a terra e in sella |
| `apps/client/examples/benchmark.rs` | Modifica | Misura con 20 persone in sella |

#### Documenti

| File | Azione | Cosa cambia e perché |
|---|---|---|
| `README.md` | Modifica | Tasto A, regole in breve e come tornare alla versione precedente |
| `docs/designs/drago.md` | Modifica | Cinque posti e cinque immagini |
| `docs/designs/content.md` | Modifica | Nuovi errori che fermano la compilazione |
| `docs/designs/multiplayer.md` | Modifica | Cosa vedono gli altri, regola delle torri, vita dell'animale non salvata |

### Verification Plan

**Casi di `crates/rules/tests/mounts.rs`:**

1.  La chiamata dura 3 secondi, 5 con il cucciolo, 1 con l'animale nel cerchio.
2.  Clic, spell, S, un secondo A, un colpo e uno stordimento la annullano. Il
    tasto destro tenuto premuto no.
3.  A 7,9 caselle l'animale c'è, a 8,1 è scomparso.
4.  In combattimento A non fa salire, neanche con l'animale accanto. Funziona dopo
    10 secondi, e un colpo al nono secondo fa ripartire il conto.
5.  In sella il danno toglie vita solo all'animale. A zero il giocatore è a piedi
    con la stessa vita di prima.
6.  Scambiare o richiamare un animale ferito non lo cura. Uno morto torna sano.
7.  In sella R, D ed F non esistono, e un client modificato non può lanciarle.
8.  Fiammata e Soffio di fuoco hanno ricariche separate.
9.  Le velocità sono 6,8, 8 e 6 caselle al secondo senza bonus delle scarpe.
10. Cambiare cavalcatura, morire o entrare in battaglia toglie l'animale a terra.
11. Su 100.000 tiri, lupo e cucciolo compaiono circa nell'1% e nel 10% dei casi.

**Comandi:**

*   `cargo test --workspace --features dev`
*   `cargo clippy --workspace --all-targets --features dev -- -D warnings`
*   `cargo fmt --all --check`
*   `cargo run --features dev --example snapshot`, poi controllo delle foto
*   `cargo run --release --example benchmark`: sopra 60 fotogrammi al secondo di
    media con 20 persone in sella
*   `cargo test --release --test online -- --ignored --nocapture full_battle`:
    99 passi su 100 sotto gli 8 millisecondi

**Prova manuale:** i quattro CUJ, in solitaria e con due giochi collegati allo
stesso server.

**Prima di pubblicare:** una copia del database, perché `0002_horses.sql`
modifica i personaggi esistenti. Server e gioco vanno aggiornati insieme: un
gioco vecchio viene rifiutato.
