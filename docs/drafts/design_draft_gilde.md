# Gilde

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Una **gilda** è un insieme di giocatori che resta nel tempo: ha un nome, un capo, dei
ruoli con i loro permessi, una cassa comune e un elenco di membri che non sparisce
quando si esce dal gioco. Si gestisce da una finestra che si apre con **G**. Si gioca
solo online, come i gruppi e la chat.

Territori e costruzioni hanno un documento a parte, `design_draft_territori.md`. Qui ci
sono le persone, i permessi e la cassa, che servono prima.

## The Problem

Oggi il gioco conosce solo il **gruppo**, e il gruppo non basta per chi vuole giocare
con le stesse persone ogni giorno:

1.  **Sparisce.** Chi si scollega esce dal gruppo, e un riavvio del server li cancella
    tutti. Ogni sera bisogna invitarsi di nuovo.
2.  **È piccolo.** Contiene al massimo 5 persone.
3.  **Non si vede.** Chi incontra qualcuno nel mondo non sa con chi gioca. Non può
    nascere né una reputazione né una rivalità.
4.  **Non raggiunge chi è via.** Il server conosce solo i personaggi presenti nel
    mondo. Non c'è un elenco di amici né un modo per sapere chi torna.
5.  **Non si può mettere niente in comune.** Il Deposito è personale: per aiutare un
    compagno bisogna incontrarsi e non c'è un posto sicuro dove lasciargli un oggetto.

Il full loot, descritto nel documento del [loot](../../docs/designs/loot.md), rende il problema
più grave: fuori dalla città chi muore perderà ciò che ha addosso, e avere compagni
fidati e una riserva comune conterà di più.

### Rischi da tenere presenti

*   **Il furto dall'interno.** Una cassa comune si può svuotare in pochi secondi. Il
    registro dice chi è stato, ma non restituisce gli oggetti. Per questo chi entra
    all'inizio può mettere e non prendere.
*   **I permessi che si allargano da soli.** Se chi gestisce i ruoli può darsi un permesso
    che non ha, basta una persona sbagliata per perdere la gilda. Le quattro regole più
    sotto servono a impedirlo.
*   **Il full loot pesa meno.** Più posti si possono comprare, meno fa male morire. È il
    motivo per cui il Deposito era stato approvato con 48 posti uguali per tutti.

## Goals

### Creare ed entrare

*   Un personaggio crea una gilda scegliendo un nome da 3 a 24 caratteri, unico senza
    distinguere maiuscole e minuscole.
*   Ogni personaggio sta in una sola gilda, o in nessuna.
*   Si entra solo su invito. L'invito vale 30 secondi, come quello del gruppo.
*   Gruppo e gilda sono indipendenti: si può fare gruppo con chi è di un'altra gilda.

### Ruoli

Un **ruolo** ha un nome, un posto in classifica e un elenco di permessi. Ogni membro ha
un solo ruolo.

*   Una gilda nuova ha tre ruoli: **Capo**, **Ufficiale** e **Recluta**. Se ne possono
    creare altri, fino a 10 in tutto, con nome e permessi a scelta.
*   Il **Capo** è sempre uno solo, sta in cima e ha tutti i permessi. Il suo ruolo non si
    può cambiare né cancellare.
*   La **Recluta** è il ruolo di chi entra e sta in fondo. Si può rinominare e se ne
    possono cambiare i permessi, ma non cancellare.
*   Cancellando un ruolo, chi lo aveva diventa Recluta.

### Permessi

| Gruppo | Permesso | Capo | Ufficiale | Recluta |
|---|---|---|---|---|
| Persone | Invitare | Sempre | Sì | No |
| Persone | Espellere | Sempre | Sì | No |
| Persone | Assegnare i ruoli | Sempre | Sì | No |
| Ruoli | Creare, cambiare e cancellare i ruoli | Sempre | No | No |
| Gilda | Scrivere il messaggio della gilda | Sempre | Sì | No |
| Gilda | Leggere il registro | Sempre | Sì | No |
| Cassa | Comprare schede | Sempre | No | No |
| Cassa | Gestire le schede: nome, ordine, chi può usarle | Sempre | No | No |
| Solo Capo | Cedere il comando, sciogliere la gilda | Sempre | Mai | Mai |

Le colonne Ufficiale e Recluta sono i valori di partenza e si possono cambiare. Tutti i
membri, senza bisogno di un permesso, vedono l'elenco, scrivono nella chat di gilda e
possono uscire. I territori aggiungeranno altri permessi, per esempio costruire e
demolire.

### Chi può dare che cosa a chi

1.  **Si agisce solo verso il basso.** Si espelle e si cambia ruolo solo a chi ha un ruolo
    più basso del proprio. Mai a un pari grado, mai a sé stessi.
2.  **Si danno solo ruoli più bassi del proprio.** Un Ufficiale non può creare un altro
    Ufficiale.
3.  **Si gestiscono solo ruoli più bassi del proprio.** Vale per crearli, spostarli in
    classifica, cambiarli e cancellarli.
4.  **Si accendono e si spengono solo i permessi che si hanno.** Chi non può espellere non
    può dare a un ruolo il permesso di espellere.

Insieme, le quattro regole impediscono a chiunque di aumentare i propri permessi o quelli
di un pari grado. Ogni invito, espulsione, cambio di ruolo e cambio di permesso finisce
nel registro.

### Capo che se ne va

*   Il Capo può cedere il comando a qualunque membro. Lui prende il ruolo subito sotto.
*   Se esce senza cederlo, il comando passa a chi ha il ruolo più alto e, a parità, è
    entrato da più tempo.
*   Quando esce l'ultima persona la gilda si scioglie e il nome torna libero.
*   Una gilda si scioglie solo con la cassa vuota. L'ultima persona non può quindi uscire
    lasciando oggetti dentro.
*   Espulsioni e cambi di ruolo funzionano anche su chi non sta giocando.

### Vedersi e parlarsi

*   Sopra la testa, **sotto il nome** del personaggio, compare il nome della gilda. Lo
    vedono tutti. Chi non ha una gilda mostra solo il proprio nome.
*   La chat ha un terzo canale, **Gilda**. TAB passa da Globale a Gruppo a Gilda. Il
    canale compare solo a chi è in una gilda.
*   Chi è in linea vede nella chat quando un membro entra nella gilda, esce o viene
    espulso.

```
       Anna
  Lupi di Brina        <- nome della gilda, più piccolo
   ▓▓▓▓▓▓▓▓▓░░         <- vita
```

### Finestra della gilda

*   **G** apre e chiude la finestra, sul lato **sinistro** dello schermo. La chiude anche
    Esc. Mentre si scrive in chat, G resta una lettera.
*   Sta sotto il riquadro del personaggio e non copre la chat né l'inventario, che si apre
    a destra. Con la finestra aperta si continua a camminare e a combattere.
*   Chi non ha una gilda ci trova il campo per crearne una e l'invito in arrivo, se c'è.
*   Chi ne ha una trova tre pagine:
    *   **Membri:** tutti, anche chi non sta giocando, con ruolo e ultimo accesso. Prima
        chi è in linea. Cliccando un membro compaiono solo le azioni permesse.
    *   **Ruoli:** la classifica dei ruoli e i permessi di ognuno. Chi non può cambiarli li
        legge soltanto.
    *   **Registro:** chi ha fatto che cosa e quando, negli ultimi 30 giorni.

```
┌ Lupi di Brina ────────────── 12/30 ┐
│ [Membri]  [Ruoli]  [Registro]      │
│ "Stasera alle 21 al drago"         │
│                                    │
│ ● Anna        Capo                 │
│ ● Bruno       Ufficiale            │
│ ● Carla       Recluta              │
│ ○ Dario       Recluta     3 giorni │
│                                    │
│ Dario:  [Cambia ruolo] [Espelli]   │
│                                    │
│ [Invita: ____________]      [Esci] │
└────────────────────────────────────┘
```

Il massimo di 30 membri nel disegno è solo un esempio: il numero è una domanda aperta.

### Schede del Deposito

La cassa in città resta quella che c'è già. Il suo contenuto si divide in **schede** da 48
posti l'una, personali e di gilda. In alto c'è **un solo selettore** con il nome della
scheda aperta. Cliccandolo compare l'elenco di tutte le schede, divise per categoria.

```
 Chiuso                                Aperto
┌ Deposito ──────────────────────┐    ┌ Deposito ──────────────────────┐
│ [ Principale       17/48   ▼ ] │    │ [ Principale       17/48   ▲ ] │
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐       │    │ ┌────────────────────────────┐ │
│ │  ││  ││  ││  ││  ││  │       │    │ │ PERSONALI                  │ │
│ └──┘└──┘└──┘└──┘└──┘└──┘       │    │ │ • Principale         17/48 │ │
│ ┌──┐┌──┐┌──┐┌──┐┌──┐┌──┐       │    │ │   Materiali          40/48 │ │
│ │  ││  ││  ││  ││  ││  │       │    │ │ + Aggiungi tab (4.000 Gold)│ │
│ └──┘└──┘└──┘└──┘└──┘└──┘       │    │ │ LUPI DI BRINA              │ │
│                                │    │ │   Per tutti          12/48 │ │
│ Peso    230 / 1.000 kg         │    │ │   Armi    solo mettere 5/48│ │
│     [ Deposita materiali ]     │    │ │ + Aggiungi tab (8.000 Gold)│ │
└────────────────────────────────┘    │ └────────────────────────────┘ │
                                      └────────────────────────────────┘
```

*   Le categorie sono **Personali** e, per chi è in una gilda, il nome della gilda. Più
    avanti se ne possono aggiungere altre, per esempio la cassa di un territorio.
*   Si vedono **solo le schede che si hanno**. Ogni riga mostra icona, nome nel colore
    scelto, posti occupati e, se l'accesso è limitato, che cosa si può fare. Le schede di
    gilda che il proprio ruolo non può vedere non compaiono.
*   **Non c'è un numero massimo di schede.** L'elenco scorre quando sono tante.
*   In fondo a ogni categoria c'è **una sola riga** per comprarne un'altra: **+ Aggiungi
    tab**, con il costo tra parentesi. Cliccandola si apre la finestra qui sotto. Le schede
    non ancora comprate e i loro prezzi non compaiono mai.
*   Nella categoria di gilda la riga compare solo a chi ha il permesso **Comprare schede**.
*   Scegliendo una scheda l'elenco si chiude. Lo chiudono anche Esc e un clic fuori.
*   Trascinando un oggetto sul selettore l'elenco si apre: lasciandolo su una scheda ci
    finisce dentro. Altrimenti, per spostarlo tra due schede, bisognerebbe passare dalla
    borsa.
*   La finestra si riapre sull'ultima scheda usata. Se non è più accessibile, si apre sulla
    prima personale.

**Aggiungere una scheda**

```
┌ Nuova scheda ──────────────────────┐
│ Nome    [ Pozioni_____________ ]   │
│ Icona   [spada] [arco] [legno] ... │
│ Colore  ■ ■ ■ ■ ■ ■ ■ ■            │
│                                    │
│ Prezzo  4.000 Gold   (ne hai 6.250)│
│          [ Annulla ]  [ Compra ]   │
└────────────────────────────────────┘
```

*   Si scelgono **nome** (da 1 a 16 caratteri), **icona** e **colore**. Icone e colori si
    prendono da un elenco: le icone sono quelle degli oggetti del gioco, i colori sono 8,
    tutti leggibili sullo sfondo scuro.
*   Il prezzo si vede prima di confermare. Se i Gold non bastano, **Compra** è spento.
*   Se il prezzo cambia mentre la finestra è aperta, per esempio perché un altro ha appena
    comprato una scheda di gilda, non si paga niente e la finestra mostra il prezzo nuovo.
*   Nome, icona e colore si cambiano dopo, gratis, con la stessa finestra: clic destro sulla
    scheda nell'elenco. Vale anche per la prima, quella gratis.

**Personali**

*   La prima scheda è gratis ed è il Deposito di oggi, con dentro ciò che c'è già.
*   Le altre si comprano con i Gold, e **ognuna costa più della precedente**. Una scheda
    comprata resta per sempre e non si rivende.
*   Il proprietario le modifica e le riordina. Nessun altro le vede.

**Di gilda**

*   La gilda parte con una scheda gratis. Le altre si comprano allo stesso modo, a un
    prezzo più alto perché le usano in molti.
*   Le compra chi ha il permesso **Comprare schede**, con i propri Gold.
*   Per ogni scheda si decide che cosa può fare ogni ruolo: **vedere**, **mettere**,
    **prendere**. All'inizio la Recluta vede e mette, l'Ufficiale anche prende.
*   Chi ha il permesso **Gestire le schede** cambia nome, icona, colore, ordine e accessi.
    Gli accessi seguono le quattro regole: solo per i ruoli più bassi del proprio.
*   Ogni oggetto messo o preso finisce nel registro, con nome, quantità e ora.
*   Chi esce o viene espulso perde l'accesso subito, anche con la finestra aperta. Gli
    oggetti che aveva messo restano alla gilda.
*   Se due persone prendono lo stesso oggetto insieme, lo riceve chi arriva prima al
    server. L'altra lo vede sparire.

**Come il server calcola il costo**

Nel gioco si vede solo il costo della prossima scheda. I numeri sono una proposta, da
correggere quando si vedrà quanti Gold si guadagnano:

*   **Personale:** 2.000 Gold per ogni scheda che si ha già. Con una scheda la prossima
    costa 2.000, con due 4.000, con tre 6.000.
*   **Di gilda:** 4.000 Gold per ogni scheda che la gilda ha già.

Il costo non raddoppia ogni volta, perché la ventesima scheda arriverebbe a più di 500
milioni di Gold: le schede sarebbero infinite solo a parole. Un personaggio nuovo parte con
1.000 Gold, quindi la seconda scheda va guadagnata.

**Peso**

Ogni scheda ha due limiti: **48 posti** e **1.000 kg**. È piena quando ne raggiunge uno.

*   Il peso serve soprattutto per i materiali, che si sommano fino a 99 per posto. Senza un
    limite, una scheda conterrebbe più di 4.700 pietre. L'equipaggiamento invece finisce
    prima i posti: 48 corazze pesanti stanno sotto i 1.000 kg.
*   La finestra mostra il peso della scheda aperta. Nell'elenco una scheda piena, per posti
    o per peso, è scritta in rosso.
*   Se di un mucchio entra solo una parte, si deposita quella e il resto torna dov'era. Vale
    anche per **Deposita materiali**. Un avviso dice "La scheda è troppo pesante".
*   Chi ha già più di 1.000 kg nel Deposito non perde niente: può solo togliere, finché non
    torna sotto il limite.

Ogni oggetto riceve un campo nuovo, `weight`, in chili:

```rust
#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    tier = 1,
    slot = Helmet,
    weight = 6.0,
    ...
)]
```

*   È **obbligatorio** in `#[item]`, `#[material]` e `#[tool]`: se manca, il gioco non si
    compila. I tier 2 e 3 lo copiano dal primo con `like`, se non lo riscrivono.
*   Deve essere maggiore di zero. Un mucchio pesa quanto i suoi pezzi sommati.
*   La scheda dell'oggetto mostra il peso, e per un mucchio anche il totale.

Pesi proposti, da correggere provando:

| Oggetto | Kg |
|---|---|
| Legno, tutti i tipi | 0,5 |
| Pietra e metallo, tutti i tipi | 1 |
| Scaglia di drago | 2 |
| Attrezzi | 3 |
| Arco e bastoni | 4 |
| Spada, mazza, Lancia del drago | 7 |
| Elmo e scarpe: stoffa, cuoio, piastre | 1, 3, 6 |
| Veste, giacca, corazza | 3, 6, 15 |
| Cavalcature | 20 |

Con questi pesi una scheda contiene circa 2.000 legni oppure 1.000 pietre.

**Che cosa comportano le schede senza limite**

*   Oggi il gioco riceve tutto il Deposito all'ingresso. Con molte schede sarebbe troppo:
    riceverà l'elenco delle schede, e gli oggetti solo di quella aperta. Aprendone una, il
    contenuto può quindi arrivare con un piccolo ritardo.
*   Anche il salvataggio cambia: si riscrive solo la scheda toccata, non tutte.

### Peso addosso

Chi porta troppo cammina più piano, **un poco per volta**. Non ci sono scatti: ogni chilo
oltre il limite toglie lo 0,35% della velocità.

| Peso addosso, a piedi | Velocità |
|---|---|
| Fino a 100 kg | Normale |
| 120 kg | -7% |
| 150 kg | -17% |
| 200 kg | -35% |
| 250 kg | -52% |
| 300 kg e oltre | -70%, e non scende più |

*   Conta tutto ciò che si ha: borsa, equipaggiamento e attrezzo. La cavalcatura equipaggiata
    non conta, perché cammina da sola. Una tenuta nella borsa sì.
*   Un equipaggiamento completo di piastre con spada e attrezzo pesa 37 kg, quindi da solo
    non rallenta mai. Restano 63 kg per ciò che si raccoglie.
*   **Non si resta mai bloccati** e non si rifiuta mai un oggetto per il peso: il limite è
    la lentezza. A 300 kg attraversare la mappa richiede circa 10 minuti invece di 3.
*   **In sella** il limite sale, e oltre si rallenta allo stesso modo. Smontando torna quello
    a piedi:

    | Cavalcatura | Limite in sella |
    |---|---|
    | Lupo di brina, il più veloce | 150 kg |
    | Cucciolo di Vharok, per combattere | 200 kg |
    | Cavallo, per tutti | 250 kg |

    Il cavallo diventa così l'animale da trasporto, e il lupo quello per fuggire.
*   Il peso si applica **dopo** tutti gli altri effetti. Una spell di velocità aiuta, ma non
    lo annulla. Nemmeno l'immunità ai rallentamenti lo toglie.
*   Chi prende il bottino di un avversario rallenta subito, anche in mezzo allo scontro.
*   Nelle battaglie sull'isola il peso non conta: lì non si trasporta niente.
*   L'inventario mostra il peso e il limite, per esempio **142 / 100 kg**, con la velocità
    persa. Oltre il limite compare anche un'icona accanto a quelle degli effetti.

I numeri sono una proposta, da correggere provando.

### Conservare

*   Gilda, ruoli, permessi, membri, cassa e registro restano dopo l'uscita, dopo un
    riavvio del server e dopo una lunga assenza.
*   Il server controlla ogni richiesta: un programma modificato non può darsi un permesso,
    entrare senza invito o prendere da una scheda vietata.
*   Un oggetto non esiste mai due volte e non sparisce, nemmeno se il server si ferma
    mentre passa da una persona alla cassa di gilda.

## Che cosa cambia rispetto al Deposito approvato

Il documento del [Deposito](../../docs/designs/deposito.md) dice cinque cose che questa bozza
sostituisce, per scelta dell'autore. Va aggiornato quando si realizzano le schede:

| Nel Deposito approvato | Qui |
|---|---|
| 48 posti uguali per tutti, non se ne possono avere altri | 48 posti gratis, altre schede si comprano senza limite |
| Altri posti con i Gold: scartata, chi gioca da più tempo accumula di più | Accettata. Solo il prezzo che cresce limita il vantaggio |
| Contano solo i posti | Contano i posti e il peso |
| Tutto il contenuto arriva all'ingresso | Arriva l'elenco delle schede, poi il contenuto di quella aperta |
| Nessun deposito condiviso con una gilda | Schede di gilda con permessi |

## Ordine dei lavori

1.  **Gilda, ruoli, finestra, chat e nome sotto il nome.** Non dipende da altro.
2.  **Peso di oggetti, schede e personaggi.** Non dipende dalle gilde: si può fare anche prima.
3.  **Prima scheda di gilda, gratis.** Le basta il Deposito, che è già nel gioco.
4.  **Comprare altre schede.** Aspetta i Gold, che arrivano con la prima parte del loot.
5.  **Territori e costruzioni.** Documento a parte.

## Non-Goals

*   Territori e costruzioni: hanno un documento a parte.
*   Alleanze tra gilde e guerre dichiarate.
*   Più ruoli per la stessa persona.
*   Permessi dati a una persona sola: si danno sempre a un ruolo.
*   Stemmi disegnati dai giocatori: servirebbe un controllo su ciò che disegnano.
*   Candidature e ricerca di una gilda: si entra solo su invito.
*   Livelli della gilda e bonus alle statistiche: chi gioca da solo diventerebbe più
    debole senza poterci fare niente.
*   Squadre dell'Arena fatte per gilda: lì ognuno continua a scegliere la sua squadra.
*   Gilde nel gioco in solitaria.

## Open Questions

*   **Colpi tra membri.** Due membri che non sono nello stesso gruppo possono ferirsi?
    Da questo dipende quanto pesa il numero massimo di membri.
*   **Numero massimo di membri.**
*   **Costo per creare una gilda.** Se è gratis, qualcuno può occupare tutti i nomi
    migliori. I Gold però non sono ancora nel gioco.
*   **Gold della gilda.** Per ora chi compra una scheda di gilda paga di tasca sua. Serve
    un fondo comune, con i suoi permessi?
*   **Limite ai prelievi.** Oltre ai permessi, si può limitare quanti oggetti un ruolo
    prende in un giorno. Rallenta un furto, ma complica anche l'uso normale.
*   **Capo assente.** Se il capo non torna più, la gilda resta bloccata. Dopo quanti
    giorni il comando passa a un altro?

## Critical User Journeys (CUJs)

### CUJ 1: Creare un ruolo su misura

*   **Given**: Anna è Capo e vuole che Carla gestisca i materiali.
*   **When**: Preme G, crea il ruolo **Magazziniere** tra Ufficiale e Recluta, gli permette
    di prendere dalla scheda "Materiali" e lo assegna a Carla.
*   **Then**: Carla può prendere da quella scheda e da nessun'altra. Il registro riporta
    le tre azioni di Anna.

### CUJ 2: Provare a darsi più potere

*   **Given**: Bruno è Ufficiale. Il Capo gli ha dato il permesso di gestire i ruoli, ma
    non quello di comprare schede.
*   **When**: Prova a dare alla Recluta il permesso di comprare schede, poi a cambiare il
    ruolo Ufficiale, poi a promuovere un amico a Ufficiale.
*   **Then**: Le tre azioni non compaiono nella finestra. Se le chiede con un programma
    modificato, il server rifiuta e non cambia niente.

### CUJ 3: Espellere chi non sta giocando

*   **Given**: Dario è Recluta e non gioca da tre giorni.
*   **When**: Bruno, Ufficiale, lo espelle.
*   **Then**: Dario sparisce dall'elenco. Al rientro non ha più una gilda, un avviso glielo
    dice e sotto il suo nome non c'è più scritto niente.

### CUJ 4: Espulso con la cassa aperta

*   **Given**: Dario ha aperto una scheda di gilda e sta trascinando una spada.
*   **When**: Viene espulso prima di rilasciarla.
*   **Then**: Le schede di gilda spariscono dalla sua finestra e la spada resta nella cassa.

### CUJ 5: Il server si ferma durante un deposito

*   **Given**: Anna sposta un arco dalla borsa a una scheda di gilda.
*   **When**: Il server si ferma in quell'istante e viene riavviato.
*   **Then**: L'arco è nella borsa di Anna oppure nella cassa di gilda, mai in tutti e due
    e mai in nessuno.

### CUJ 6: Il capo se ne va

*   **Given**: Una gilda ha un Capo, due Ufficiali e otto Reclute.
*   **When**: Il Capo esce senza cedere il comando.
*   **Then**: L'Ufficiale entrato da più tempo diventa Capo. Tutti quelli in linea lo
    leggono in chat.
