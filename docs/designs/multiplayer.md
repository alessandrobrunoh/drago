# Multiplayer: parte iniziale

Un solo mondo condiviso, un solo server in Europa. Si procede a piccoli passi: i
combattimenti 100 contro 100 sono l'obiettivo futuro, non il punto di partenza.
Il gioco in solitaria descritto in [drago.md](drago.md) continua a funzionare.

**Finito quando:** esci, riavvii il server, rientri e ti ritrovi nello stesso
punto con gli stessi oggetti.

## Fuori da questa parte

*   Login con Discord, prova con 200 giocatori finti, più zone.
*   Eventi di gioco in Parquet su S3, analizzati con DuckDB.
*   Gilde, più battaglie contemporanee, classifiche e premi.

## Combattimento tra giocatori

*   Nel mondo aperto tutti contro tutti, tranne i membri dello stesso gruppo.
*   La città attorno alla partenza è una zona sicura: chi è dentro non può essere
    ferito, animale compreso, e non può ferire. Cure e potenziamenti lanciati da
    dentro non aiutano chi è fuori. Conta dove si trova ognuno quando il colpo
    arriva. I dettagli sono in [city.md](city.md), "Zona sicura".
*   Cure e potenziamenti ad area aiutano anche gli alleati, che non si possono
    ferire.
*   Le spell degli avversari si vedono in rosso a terra, come quelle dei nemici.
*   Chi muore torna al punto di partenza dopo 3 secondi. Ciò che portava resta a terra
    in una sacchetta che chiunque può svuotare; conserva i Gold e ciò che è nel Deposito.
    In una battaglia non si perde niente. I dettagli sono in [loot.md](loot.md).
*   Chi è alleato lo decide `side_of` (`crates/rules/src/actors/mod.rs`), e solo
    lei: la squadra durante una battaglia, il gruppo nel mondo aperto.

**In combattimento** è chi ha dato o ricevuto un colpo negli ultimi 10 secondi.
Non può cambiare spell né equipaggiamento. Per tutti gli altri la vita torna da
sola, del 3% al secondo. Vale anche in solitaria.

## Chat e gruppi

*   **Chat:** Invio apre il campo di testo. Con TAB si sceglie tra il canale
    globale, letto da tutti, e quello del gruppo. Mentre si scrive gli altri tasti
    non fanno niente.
*   **Limiti:** 120 caratteri per messaggio e 5 messaggi in 10 secondi, inviti
    compresi. I messaggi non si salvano.
*   **Gruppo:** da 2 a 5 persone. Si invita con `/invite Nome` o dalla tabella di
    TAB, e l'invito vale 30 secondi. `/leave` lascia il gruppo. Valgono anche
    `/invita` e `/esci`. Chi si scollega esce, e chi resta solo non è più in un
    gruppo.
*   **Finestra del gruppo:** nomi e vita, partendo da sé, e il pulsante per
    uscire. In battaglia mostra la squadra. Si trascina, resta sempre intera nello
    schermo e il suo posto si salva con le impostazioni.

## Cattura i punti

Due squadre fino a 10 persone su un'isola nel cielo, una battaglia alla volta.

1.  Il pulsante "Arena" mette in coda: si apre la sala d'attesa, che copre lo
    schermo. Ognuno entra per sé. Chi combatte o è morto non può entrare.
2.  Nella sala si vede chi c'è, in quale squadra e chi è pronto. Si compare accanto
    al proprio gruppo, o dove ci sono meno persone, poi ognuno sceglie la squadra
    che vuole. Le squadre possono avere numeri diversi.
3.  Quando tutti sono pronti, con almeno una persona per squadra, partono 10
    secondi. Se qualcuno entra, cambia squadra o non è più pronto, il conto si
    ferma e riparte da capo.
4.  Ognuno compare nella propria base con vita piena e spell pronte.
5.  Alla fine si torna dov'era prima, con la vita piena.

Nella sala il personaggio resta fermo dov'era: il server rifiuta ogni suo comando
e nessuno può ferirlo. Si esce quando si vuole. Durante una partita la sala
raccoglie già le persone per la successiva.

| Regola | Valore |
|---|---|
| Punti di ogni squadra all'inizio | 500 |
| Morte di un compagno | -10 punti |
| Torre in mano agli avversari | -1 punto ogni 2 secondi |
| Cattura di una torre neutrale, da soli | 10 secondi. In più persone è più veloce |
| Ritorno dopo la morte | 8 secondi, nella propria base |
| Durata massima | 10 minuti |

*   **Torri:** sono tre. Appartengono a chi resta nel cerchio. Se ci sono entrambe
    le squadre la torre è contesa e non cambia. I morti, chi è in sella e chi ha
    perso la connessione non contano.
*   **Basi:** sono due, quella azzurra a sinistra e quella rossa a destra. Chi è
    nella propria base non può essere colpito e non può lanciare spell. Gli
    avversari non possono entrare.
*   **Fine:** perde chi arriva a zero punti o resta senza persone. Allo scadere del
    tempo vince chi ha più punti.
*   **TAB:** uccisioni, morti, danni, cure e torri di tutti i partecipanti. Danni e
    cure contano solo la vita davvero tolta o ridata.
*   **Mappa in basso a destra:** il proprio lato si vede ovunque. Gli avversari
    compaiono solo se il server li ha già mandati perché vicini. Le basi sono
    quadrati grandi, le torri cerchi piccoli del colore di chi le tiene.

L'isola sta in un angolo della stessa mappa, a 64 caselle dal mondo aperto. Nessuno
vede da una parte all'altra e nessuno ci arriva a piedi, quindi non servono un
secondo mondo né caricamenti.

## Parti

| Parte | Contenuto |
|---|---|
| `crates/rules` | Le regole del gioco e i dati che viaggiano in rete. Nessuna grafica |
| `crates/server` | Mondo condiviso, porta di rete, login, database |
| `src` | Grafica, interfaccia, comandi, collegamento al server |

Le regole sono le stesse ovunque. In solitaria girano sul computer di chi gioca,
online girano solo sul server. Il giocatore invia intenzioni (`PlayerCommand`):
destinazione, attacco a un nemico, lancio di una spell, spostamento di un oggetto,
raccolta da un albero, richiesta a un artigiano. Il server controlla ogni valore,
perché un programma modificato può inviare qualsiasi cosa.

Anche i comandi dati in anticipo aspettano sul server, separati per ogni giocatore
(`Queue` in `crates/rules/src/actors/player/mod.rs`). Così online il gioco
risponde come in solitaria. Unica differenza: la finestra delle impostazioni non ferma il
mondo, perché è condiviso.

## Rete

*   `bevy_replicon` con `renet`, su UDP. Il server aggiorna i giocatori 20 volte
    al secondo e simula 60 passi al secondo.
*   Ognuno riceve solo ciò che si trova entro due blocchi di mappa. Borsa, Deposito,
    ricariche, statistiche, Fama e nemico inseguito arrivano solo al proprietario.
    L'arma in mano la vedono tutti.
*   Chi è in sella, la vita del suo animale e gli animali lasciati a terra li
    vedono tutti. La chiamata in corso e il cerchio arrivano solo al proprietario.
*   Città, artigiani e ciò che si raccoglie da ogni casella non viaggiano in rete:
    ogni computer li ricava dalla mappa. Un albero o un masso da cui qualcuno ha
    preso dei pezzi arriva solo a chi è vicino.
*   Ricariche, stati e tempi di lancio si inviano solo quando iniziano: poi ogni
    computer fa scorrere il tempo da sé.
*   Tra un aggiornamento e l'altro i personaggi scivolano verso l'ultima
    posizione ricevuta. Il proprio no: vedi "Risposta immediata".
*   Chat, gruppi e coda viaggiano in `SocialCommand`. Il nome di chi scrive lo
    mette il server.
*   Vita e posizione dei compagni lontani arrivano una volta al secondo, solo al
    loro lato. Punti e torri arrivano cinque volte al secondo a chi combatte. Agli
    altri basta sapere quante persone sono in coda e se l'isola è libera. I nomi di
    chi è nella sala d'attesa arrivano solo a chi c'è dentro.
*   Con 20 persone che combattono senza sosta attorno a una torre, sul Mac M1 un
    passo del server dura circa 1,4 ms, e 99 su 100 stanno entro 4,2 ms. Il limite
    è 8 ms. Lo misura `crates/client/tests/online/crowd.rs`.

## Risposta immediata

Online decide il server, ma la sua risposta arriva dopo un giro di rete. Per il
solo personaggio di chi gioca il disegno non la aspetta
(`crates/client/src/render/predict.rs`):

*   **Camminata:** al click il client calcola il percorso con le stesse funzioni
    del server e muove subito il disegno. La posizione usata da regole, colpi,
    distanze e mira resta quella del server.
*   **Accordo:** ogni posizione del server si confronta con dove il disegno era un
    ping prima. Una piccola differenza si assorbe senza scatti. Oltre 1,5 caselle,
    o se il server sta fermo, vale il server. Stordimento, radici, spinte, scatti,
    teletrasporti, morte, caricamenti e sella riportano subito al server. Da fermo
    il personaggio è esattamente dove dice il server.
*   **Girarsi e lanciare:** il personaggio guarda subito dove va o dove mira e
    inizia il lancio che il client vede possibile, fermandosi o rallentando come
    chiede la spell. Se il server non conferma, si torna a ciò che dice. Danni,
    ricariche, mana, suoni dei colpi ed effetti sugli altri restano del server.
*   **Ordini che cammina il server:** attacco, raccolta, portali e simili partono
    come prima, dopo la risposta.

I muri creati dalle spell li conosce solo il server: contro uno di essi il
disegno avanza per un momento e torna indietro.

## Ingresso e uscita

1.  Il gioco invia nome e password al server con una richiesta HTTP.
2.  Il server controlla la password, legge il personaggio e risponde con un
    lasciapassare cifrato che vale 30 secondi.
3.  Con il lasciapassare il gioco si collega al mondo.

*   La password si conserva solo come impronta Argon2id.
*   Un secondo accesso chiude il primo e riprende il personaggio com'era.
*   Chi si scollega in combattimento o durante una battaglia resta nel mondo per 20
    secondi. Se rientra in tempo continua da lì.
*   Da uno stesso indirizzo si accettano 10 accessi al minuto e 10 account nuovi
    all'ora.

## Server pubblico

Da solo il server accetta solo collegamenti dallo stesso computer. Per aprirlo a
tutti si usa la cartella `deploy`, con tre programmi sulla stessa VPS:

| Programma | Raggiungibile da fuori | Compito |
|---|---|---|
| Traefik | 80 e 443, TCP | Risponde al login in HTTPS e passa la richiesta al server |
| Server | 4700, UDP | Mondo di gioco. Il suo traffico è già cifrato |
| PostgreSQL | No | Account, personaggi, oggetti |

*   Il servizio di login non cifra: solo Traefik deve poterlo raggiungerlo. Traefik
    comunica l'indirizzo di chi si collega, usato per contare i tentativi.
*   Il gioco rifiuta di inviare la password a un indirizzo senza HTTPS, tranne
    allo stesso computer.
*   L'indirizzo del server viene scritto nel gioco quando lo si prepara
    (`DRAGO_SERVER`), così i giocatori non configurano nulla.
*   Manca ancora il recupero della password: chi la dimentica perde il
    personaggio, perché non viene chiesta un'email.

## Dati salvati

PostgreSQL. Lo schema è in `crates/server/migrations`.

| Tabella | Contenuto |
|---|---|
| `accounts` | Nome, impronta della password, data di creazione |
| `characters` | Account, nome, posizione, vita, Gold, Fama |
| `character_statuses` | I buff che restano dopo la morte, con i secondi rimasti |
| `items` | Numero unico, tipo, proprietario o sacchetta, posto, spell scelte, quantità, firma di chi l'ha creato |
| `item_log` | Chi ha ottenuto o ceduto un oggetto, e quando |
| `sacks` | Le sacchette e i mucchietti di Gold a terra: nome, posizione, Gold, secondi rimasti |
| `market_orders` | Gli ordini aperti nei [mercati](mercato.md): proprietario, oggetto, prezzo, pezzi rimasti, Gold bloccati, fee |
| `trades` | Ogni vendita conclusa: chi, che cosa, a quanto, quando |
| `gold_totals` | Tutti i Gold creati e tolti dal gioco, divisi per motivo |

*   Ogni oggetto è una sola riga con un solo proprietario. Lo è anche un mucchio di
    materiali, da 1 a 99 pezzi: `item_log` registra quando nasce o sparisce, non
    ogni pezzo aggiunto.
*   Il posto è nella borsa, addosso, nel [Deposito](deposito.md) di una città, in una
    [sacchetta](loot.md), in un ordine o nei Ritiri di un [mercato](mercato.md): uno solo.
    Lo controlla anche il database.
*   Tutto ciò che cambia in un passo si scrive in un'unica operazione, che riesce per
    intero o non lascia traccia. Un server che si ferma a metà di uno scambio non duplica
    e non perde niente.
*   La firma è il nome del personaggio che ha creato l'oggetto. La scrive il server e
    non cambia più. Materiali e oggetti trovati non ce l'hanno.
*   Le statistiche restano nel codice. Il database conosce solo il nome fisso
    dell'oggetto (`ItemId::key`), che non deve mai cambiare.
*   Oggetti, Gold, ordini e sacchette si salvano a ogni cambiamento. Posizione, vita, Fama,
    tempo rimasto ai buff, alle sacchette e ai mucchietti ogni 30 secondi, all'uscita e quando il server si
    spegne.
*   Il tempo di un buff salvato non passa mentre il personaggio è fuori dal gioco. Un buff che
    non esiste più si ignora e non impedisce di entrare.
*   Nemici, drago, la sua cassa, gruppi e battaglie non si salvano, e
    nemmeno i pezzi presi da alberi e massi: dopo un riavvio sono tutti pieni. Di
    chi è in battaglia si salva il posto in cui era prima, con la vita piena: un
    riavvio non lascia nessuno sull'isola.
*   Dell'animale si salva solo l'oggetto. Chi rientra è a piedi, e la vita
    dell'animale riparte da piena.
*   Il mondo non aspetta mai il database: lascia il lavoro in una coda, e un solo
    esecutore lo svolge in ordine. Se il database non risponde, riprova. Se rifiuta una
    scrittura per un errore, il server si ferma: continuare vorrebbe dire giocare con
    qualcosa che non si può più salvare.

Un oggetto preso compare subito nella borsa, senza aspettare la conferma del database.
Se il server si interrompe si torna a un istante prima, con l'oggetto ancora dov'era.
