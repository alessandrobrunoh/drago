# Territori, costruzioni e assedi

*   **Author:** Alessandro Bruno
*   **Status:** Draft, da studiare
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Sulla mappa ci sono dei terreni segnati. Una gilda ne conquista uno e lì dentro costruisce
la sua base: mura, porte ed edifici. Le altre gilde possono assediarla in orari stabiliti e
portargliela via.

Dipende dal documento delle gilde, `design_draft_gilde.md`.

## Prima prova giocabile

L'obiettivo è provare una base costruita, difesa e conquistata da due gilde.
Per non dipendere dal bilanciamento dell'economia, partire con un solo terreno
di prova, due gilde predisposte, materiali, martelli, picconi e stendardi forniti,
e un calendario di test accelerato. Le regole dei due giorni e degli orari
restano quelle del gioco normale; si accorcia solo l'attesa nella prova.

1. **Costruzione:** pianta standard, Core fisso e piazzole per muri e porte.
   Nessun editor libero e nessuna macchina d'assedio.
2. **Assedio:** provare sia una difesa riuscita al primo round sia il passaggio
   al secondo. Verificare che le brecce restino aperte tra le finestre, che più
   di tre portatori non diano più di tre stack a un personaggio e che il Core
   accetti solo i colpi di piccone degli attaccanti nella seconda finestra.
3. **Conquista:** interrompere un tentativo senza consumare lo stendardo, poi
   completarlo con l'aura attiva. Verificare che si consumi solo lo stendardo
   usato e che il vincitore erediti l'intera base superstite, compresi i danni.

Fuori dalla prova: rivendicazione dei terreni neutri, trasferimento tra terreni,
benefici economici, mantenimento, alleanze e layout liberi. La prova inizia con
un terreno già assegnato; queste decisioni non bloccano il primo assedio.

| Decisione | Stato |
|---|---|
| 1. Dove si costruisce | **Scelta:** in punti fissi |
| 2. Come si vince un assedio | **Scelta:** due giorni; nel secondo si distrugge il Core con il piccone, poi si rivendica il terreno |
| 3. A che ora si assedia | **Scelta per la prima prova:** orario fisso per terreno |
| 4. Chi assedia e quanti terreni può possedere | **Scelta per la prima prova:** una gilda attaccante per terreno, un terreno posseduto per gilda |
| 5. Che cosa dà un territorio | **Scelta:** il vincitore eredita tutta la base superstite; altri benefici da scegliere |
| 6. Che cosa si costruisce e quanto costa | **Proposta per la prima prova:** pianta standard con piazzole opzionali; costi da scegliere |
| 7. Mantenimento e abbandono | Da scegliere |

## The Problem

1.  **Le gilde non hanno un motivo per combattere.** Drago e campi di nemici tornano da
    soli e sono di chi arriva prima. Vincere uno scontro non lascia niente sulla mappa.
2.  **Il mondo è uguale per tutti e per sempre.** Niente di ciò che fanno i giocatori resta
    dopo che se ne vanno.
3.  **Fuori dalla città il pericolo è uguale ovunque.** Non si può scegliere quanto
    rischiare per quanto guadagnare.

## Com'è il gioco oggi

*   La mappa è un quadrato di 704 caselle per lato. In linea retta si va dalla città al
    drago in circa due minuti e mezzo, quindi **è piccola**.
*   Client e server la costruiscono ognuno per conto proprio partendo dallo stesso numero, e
    **mentre si gioca non cambia mai**. I muri costruiti dai giocatori non possono nascere
    così: vanno salvati, inviati a chi è vicino e tolti quando crollano.
*   Tutto si basa su quali caselle sono libere: camminare, mirare, spingere, i nemici. Un
    muro nuovo deve cambiare tutto questo nello stesso istante per tutti.
*   Le mura della città esistono già, con il loro disegno e le caselle bloccate. Si possono
    riusare.
*   I campi di nemici nascono quasi ovunque, circa uno ogni 24 caselle. I terreni vanno
    quindi tenuti liberi quando la mappa viene costruita.
*   Chi muore perde tutto e dopo 3 secondi rinasce in città.
*   Solo chi è nello stesso gruppo, al massimo 5 persone, non si ferisce a vicenda.
*   Le torri dell'isola si conquistano già restandoci vicino. Più persone, più in fretta, e
    in sella non si conta.

## Come fa Albion

*   **Zone a colori.** Blu e gialle sono le più sicure, nelle rosse e nelle nere vale il
    full loot. Più rischio, risorse migliori.
*   **Territori in punti fissi**, decisi da chi ha fatto il gioco. Si attaccano solo in un
    orario preciso.
*   **Nascondigli** (hideout) costruiti dalle gilde. Il posto è libero, ma con molte regole.
    Nella guida del 2021: uno per gilda in ogni regione, terreno piano, lontano da ingressi,
    campi di nemici e altri nascondigli. Consumano provviste ogni giorno.
*   **Si costruisce dentro il nascondiglio**, in un numero fisso di posti. Non si mettono
    muri in mezzo alla mappa.

## Rischi da tenere presenti

*   **Attacchi mentre nessuno gioca.** Se una base si può distruggere alle quattro di notte,
    vince chi dorme meno.
*   **Vince sempre la stessa gilda.** Se un territorio dà Gold e i Gold danno mura più forti,
    chi è avanti non si raggiunge più.
*   **Vince chi è di più.** In mezzo alla mappa non si può impedire a trenta persone di
    attaccarne cinque. Le mura devono aiutare chi è in pochi, senza renderlo imbattibile.
*   **Nessuno da attaccare.** Con due o tre gilde i territori restano vuoti o sempre degli
    stessi.
*   **Rovine ovunque.** Senza un costo per mantenerle, le basi abbandonate restano per sempre.

## I terreni

*   Per iniziare sono **12**, di circa 24 caselle per lato, scelti a mano: terreno piano,
    lontano da città, sentieri, drago e montagne. Che ci stiano davvero tutti e 12 sulla
    mappa di oggi va ancora controllato.
*   Al centro di ognuno c'è il **Core**, un cristallo. Mostra il nome della gilda che lo possiede e
    si vede anche sulla mappa del mondo.
*   Il Core e il perimetro edificabile non si spostano. La prima versione usa
    una pianta standard e non permette di piazzare pezzi su caselle arbitrarie.
*   Attorno al terreno resta una fascia libera dove nessuno costruisce: è il campo di
    battaglia.

## L'assedio

L'assedio si gioca in **due giorni**. I numeri e il funzionamento dettagliato qui sotto sono proposte.

```mermaid
flowchart LR
    A["In pace: le mura non si danneggiano"] --> B["Dichiarazione, almeno 24 ore prima"]
    B --> C["Preparazione"]
    C --> D["Giorno 1: aprire una breccia e raggiungere il Core"]
    D -->|"Obiettivo mancato"| F["Protezione di 2 giorni"]
    D -->|"Obiettivo raggiunto"| H["Giorno 2: distruggere il Core e rivendicare"]
    H -->|"Difesa riuscita"| F
    H -->|"Attacco riuscito"| G["Il terreno cambia gilda"]
    G --> F
    F --> A
```

1.  **In pace** mura ed edifici non si possono danneggiare, a nessuna ora. Le persone invece
    sì: il terreno non è una zona sicura.
2.  **Dichiarazione.** Chi ha il permesso **Dichiarare assedi** va davanti al terreno e paga
    un costo. Per lanciare la dichiarazione deve avere con sé uno **stendardo da campo**.
    La gilda che difende riceve un avviso, anche al prossimo ingresso di chi non sta giocando.
3.  **Preparazione.** Chi difende ripara e raccoglie materiali. Chi attacca porta martelli,
    picconi e stendardi da campo.
4.  **Finestre di battaglia.** Ciascuna dura 30 minuti. Mura e porte si possono danneggiare
    solo durante la finestra, e solo dalla gilda che ha dichiarato. Chiunque altro può
    entrare e combattere, ma non può far avanzare gli obiettivi dell'assedio.
    Tra le due finestre la base resta ai difensori: possono riparare i pezzi rimasti,
    ma non ricostruire quelli abbattuti fino alla conclusione dell'assedio.
5.  **Dopo.** Per 2 giorni nessuno può dichiarare un altro assedio lì.

### Come si attacca

#### Stendardi da campo

Lo stendardo da campo è un oggetto portatile, distinto dal **Core** al
centro del terreno. Più giocatori possono attivarlo: l'aura segue il portatore e dà
un buff agli alleati nel suo raggio. Non c'è un limite al numero di stendardi attivi
nella battaglia: il limite è **3 stack per personaggio**, uno per portatore distinto.
Con cinque portatori vicini si resta a 3 stack; se tre si allontanano, si scende a 2.

**Proposta da provare:** una sola aura attiva per portatore, disponibile a entrambe
le gilde durante la finestra dell'assedio. Si spegne a morte, disconnessione o fine
della finestra; il buff non resta quando si esce dal raggio. Il portatore è
riconoscibile in campo e il buff mostra `1/3`, `2/3` o `3/3`. Ogni stack riduce i
danni subiti dai giocatori e aumenta la velocità degli attacchi base, compresi
quelli del martello contro le mura e del piccone contro il Core. I colpi arrivano più spesso: non aumenta
il danno per colpo e non accelera le abilità. Restano da fissare valori, raggio,
durata, cooldown e se la dichiarazione consuma lo stendardo.

#### Martelli d'assedio

Per la prima versione si colpiscono le mura da vicino con gli attacchi base del
martello. Propongo la stessa regola per le porte. Il Core è un cristallo e si
colpisce invece con gli attacchi base del piccone. Arieti e catapulte sono rinviati.

### Come si difende

| Mezzo | A che cosa serve | Punto debole |
|---|---|---|
| **Mura** | Costringono gli attaccanti ad aprire una breccia | Cedono ai martelli |
| **Porta** | La aprono solo i membri della gilda | È il punto più fragile |
| **Riparare** | Rimette vita a un pezzo usando materiali | Chi ripara sta fermo ed è scoperto |
| **Uscire** | Fermare i giocatori con i martelli e disperdere i portatori | Fuori si combatte senza protezione |

### Che cosa cambia nel resto del gioco

*   **I membri della stessa gilda non devono ferirsi durante l'assedio.** Oggi più di 5
    alleati si colpirebbero tra loro. La domanda aperta sui colpi tra membri, nel documento
    delle gilde, resta solo per il resto del tempo.
*   **Rinascere.** Se chi muore torna in città, rientra dopo uno o tre minuti a piedi e
    senza equipaggiamento. Ogni morte pesa quindi molto. Un punto di rinascita nel terreno
    aiuterebbe chi difende, uno anche per chi attacca renderebbe le morti meno importanti.
*   **Uscire e rientrare nel gioco.** Chi non è della gilda e rientra dentro un terreno
    altrui viene messo fuori. Altrimenti basterebbe uscire dal gioco lì dentro in pace e
    ricomparire oltre le mura quando inizia l'assedio.
*   **Server fermo durante l'assedio.** L'assedio si annulla e si ripete il giorno dopo, con
    le mura com'erano all'inizio e senza pagare di nuovo.

## Decisioni da prendere

### 2. Come si vince un assedio

**Giorno 1 — Breccia.** Gli attaccanti aprono una breccia e raggiungono il Core,
che è ancora invulnerabile. Se ci riescono si sblocca la seconda finestra;
altrimenti il territorio resta ai difensori e l'assedio termina.

**Giorno 2 — Core.** Il cristallo diventa vulnerabile agli attacchi base dei
picconi della gilda attaccante. Distruggerlo non trasferisce il terreno: sblocca
la rivendicazione.

**Scelta per la rivendicazione:** per iniziare la canalizzazione presso il Core
distrutto, un membro autorizzato della gilda attaccante deve avere attivato il
proprio stendardo da campo. L'aura deve restare attiva fino alla fine: se si
spegne, la canalizzazione si interrompe. Solo a conquista riuscita si distrugge
lo stendardo usato da chi ha completato la canalizzazione e la sua aura termina.
Un tentativo interrotto non consuma lo stendardo.

**Proposta per la canalizzazione:** dura 20 secondi e si interrompe se chi canalizza
si muove o subisce danni da un nemico, e può essere ritentato entro la stessa
finestra. Solo completandolo il terreno cambia mano. Se il tempo scade, la
gilda difensora mantiene il terreno e il Core torna integro a battaglia finita.
La distruzione non apre la rivendicazione a gilde terze.

**Scelta:** il Core non si può riparare durante la finestra decisiva.

**Da provare:** mostrare vita e stato di vulnerabilità del Core in gioco. Bilanciare vita e danni in modo
che un gruppo con tre stack non possa chiudere l'assedio prima che chi difende
abbia il tempo di reagire.

### 3. A che ora si assedia

**Scelta per la prima prova: C, orario fisso per terreno.** La mappa mostra
l'orario del terreno. Alla dichiarazione, il primo scontro viene fissato alla
prima finestra utile con almeno 24 ore di preavviso; il secondo, se sbloccato,
si gioca alla stessa ora il giorno dopo. Le due date sono visibili fin dalla
dichiarazione (la seconda è segnata come condizionata) e le gilde non possono
spostarle. Gli orari esatti restano da scegliere.

**A. Un orario uguale per tutti**, per esempio ogni sera dalle 21:00 alle 21:30.

*   *Pro:* tutti sanno quando esserci. Una gilda con tre terreni deve difenderli insieme,
    quindi è più difficile tenerne molti.
*   *Contro:* chi non può a quell'ora non partecipa mai.
*   *Quando non funziona:* se tutti si ammassano nello stesso posto e il server rallenta.

**B. Lo sceglie chi difende**, dentro una fascia, per esempio tra le 18:00 e le 23:00. Un
cambio vale solo dopo 2 giorni.

*   *Pro:* ogni gilda difende quando c'è davvero.
*   *Contro:* chi attacca si deve adattare sempre.
*   *Quando non funziona:* una gilda con più terreni mette orari diversi e li difende tutti
    con le stesse persone.

**C. Ogni terreno ha il suo orario**, scritto sulla mappa. Per esempio quattro alle 18:00,
quattro alle 21:00 e quattro alle 23:00.

*   *Pro:* ogni gilda sceglie il terreno adatto a quando gioca. Le battaglie sono sparse.
*   *Contro:* l'orario conta più della posizione.
*   *Quando non funziona:* se quasi tutti giocano alla stessa ora, i terreni degli altri
    orari restano vuoti.

### 4. Chi assedia e quanti terreni può possedere

*   **Una sola gilda attaccante per terreno.** La prima dichiarazione valida riserva
    entrambe le finestre alla stessa gilda; le altre non possono dichiarare sullo stesso
    terreno finché l'assedio è aperto, né avanzarne gli obiettivi.
*   **Proposta contro gli assedi finti:** se gli attaccanti non si presentano, il terreno
    torna contendibile senza i due giorni di protezione. Resta da definire come rilevare
    l'assenza e come evitare che la stessa gilda riprenoti subito il terreno.
*   **Un solo terreno posseduto per gilda nella prima versione.** Resta da decidere
    come una gilda già insediata possa trasferirsi su un altro terreno.
*   Come si prende un terreno libero.

### 5. Che cosa dà un territorio

**Cambio di proprietà:** il vincitore eredita il terreno e tutte le costruzioni
superstiti così come sono, incluse mura e porte danneggiate. I pezzi distrutti
non ricompaiono: le brecce restano aperte finché il nuovo proprietario non
ricostruisce. Le porte passano sotto il controllo della nuova gilda.

Materiali, Gold, Deposito fuori città, artigiani e rinascita non fanno parte
della prima prova. L'eventuale trasferimento di contenuti di un futuro Deposito
territoriale resta da definire; non è implicito nel trasferimento della base.

### 6. Che cosa si costruisce e quanto costa

**Proposta per la prima prova:** ogni terreno usa la stessa pianta base: Core
al centro, perimetro con segmenti di mura e due varchi prestabiliti per le porte.
Dopo la rivendicazione c'è il Core e ci sono le piazzole vuote; le difese non
appaiono gratis. Chi ha il permesso **Costruire** interagisce con una piazzola
vuota, vede il pezzo previsto e il costo in materiali, e conferma.

*   **Pezzi iniziali:** muro e porta. Le piazzole delle porte non accettano muri;
    i corridoi interni e l'accesso al Core restano sempre liberi.
*   **Un minimo di personalizzazione:** la gilda sceglie quali tratti fortificare
    per primi. Nessuna griglia libera, rotazione, upgrade o torre in questa prova.
*   **Durante l'assedio:** non si posano nuovi pezzi dalla prima finestra fino alla
    fine della contesa. Tra le due serate si possono riparare i pezzi rimasti,
    ma non ricostruire quelli abbattuti.
*   **Dopo la prima prova:** se la pianta standard funziona ma le basi si somigliano
    troppo, introdurre due o tre piante prevalidate prima di valutare un editor libero.

Restano da provare costo, vita e tempo di costruzione di muri e porte.

### 7. Mantenimento e abbandono

Che cosa consuma una base e dopo quanto crolla se nessuno se ne occupa.

## Open Questions

*   **Zone più o meno pericolose.** Si possono aggiungere anche dopo, i terreni fissi non ne
    hanno bisogno. Il documento del [loot](../../docs/designs/loot.md) approvato dice che si perde
    tutto **ovunque** fuori dalla città: zone più sicure cambierebbero quella scelta.

## Alternatives Considered

*   **Costruire ovunque.** Rinviata dall'autore: per ora si parte da punti fissi. A ogni muro
    il server dovrebbe controllare che nessun passaggio della mappa resti chiuso, e in pochi
    giorni una mappa così piccola si riempirebbe.
*   **Una base per regione, in un punto a scelta.** Rinviata dall'autore: per ora si parte da
    punti fissi. Richiede prima di dividere la mappa in regioni e di scrivere le regole di
    distanza.

## Additional Resources

*   [Guida ai nascondigli, 2021](https://devtrackers.gg/albion/p/fcac9303-hideouts-a-detailed-guide)
*   [Guerre tra gilde e territori](https://gamemarket.gg/news/albion-online/how-does-albion-online-guild-warfare-work-territories)
*   [Gestione dei territori](https://guildorder.com/games/albion/wiki/territory-management)
*   [Zone e colori](https://albionfreemarket.com/articles/view/albion-online-guide-to-zones-and-flagging)

La prima descrive una versione del 2021 e le altre non sono ufficiali. Alcune regole
possono essere cambiate.
