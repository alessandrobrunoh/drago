# Multiplayer: parte iniziale

Un solo mondo condiviso, un solo server in Europa. Si procede a piccoli passi: i
combattimenti 100 contro 100 sono l'obiettivo futuro, non il punto di partenza.
Il gioco in solitaria descritto in [drago.md](drago.md) continua a funzionare.

**Finito quando:** esci, riavvii il server, rientri e ti ritrovi nello stesso
punto con gli stessi oggetti.

## Fuori da questa parte

*   Login con Discord, server online, prova con 200 giocatori finti, più zone.
*   Eventi di gioco in Parquet su S3, analizzati con DuckDB.
*   Combattimento tra giocatori. **Domanda aperta:** chi può attaccare chi.
    Finché non c'è una risposta, i giocatori sono alleati.

## Parti

| Parte | Contenuto |
|---|---|
| `crates/rules` | Le regole del gioco e i dati che viaggiano in rete. Nessuna grafica |
| `crates/server` | Mondo condiviso, porta di rete, login, database |
| `src` | Grafica, interfaccia, comandi, collegamento al server |

Le regole sono le stesse ovunque. In solitaria girano sul computer di chi gioca,
online girano solo sul server. Il giocatore invia intenzioni (`PlayerCommand`):
destinazione, lancio di una spell, spostamento di un oggetto. Il server controlla
ogni valore, perché un programma modificato può inviare qualsiasi cosa.

## Rete

*   `bevy_replicon` con `renet`, su UDP. Il server aggiorna i giocatori 20 volte
    al secondo e simula 60 passi al secondo.
*   Ognuno riceve solo ciò che si trova entro due blocchi di mappa. Borsa,
    ricariche e statistiche arrivano solo al proprietario. L'arma in mano la
    vedono tutti.
*   Ricariche, stati e tempi di lancio si inviano solo quando iniziano: poi ogni
    computer fa scorrere il tempo da sé.
*   Tra un aggiornamento e l'altro i personaggi scivolano verso l'ultima
    posizione ricevuta.

## Ingresso e uscita

1.  Il gioco invia nome e password al server con una richiesta HTTP.
2.  Il server controlla la password, legge il personaggio e risponde con un
    lasciapassare cifrato che vale 30 secondi.
3.  Con il lasciapassare il gioco si collega al mondo.

*   La password si conserva solo come impronta Argon2id.
*   Un secondo accesso chiude il primo e riprende il personaggio com'era.
*   Chi si scollega entro 10 secondi da un colpo dato o ricevuto resta nel mondo
    per 20 secondi.
*   **Il login non è cifrato.** Il server accetta solo collegamenti dallo stesso
    computer. Prima di aprirlo ad altri servono HTTPS e un limite ai tentativi.

## Dati salvati

PostgreSQL. Lo schema è in `crates/server/migrations`.

| Tabella | Contenuto |
|---|---|
| `accounts` | Nome, impronta della password, data di creazione |
| `characters` | Account, nome, posizione, vita |
| `items` | Numero unico, tipo, proprietario, posto, spell scelta |
| `item_log` | Chi ha ottenuto o ceduto un oggetto, e quando |

*   Ogni oggetto è una sola riga con un solo proprietario.
*   Le statistiche restano nel codice. Il database conosce solo il nome fisso
    dell'oggetto (`ItemId::key`), che non deve mai cambiare.
*   Gli oggetti si salvano a ogni cambiamento. Posizione e vita ogni 30 secondi,
    all'uscita e quando il server si spegne.
*   Nemici, drago, cassa e oggetti a terra non si salvano.
*   Il mondo non aspetta mai il database: lascia il lavoro in una coda, e un solo
    esecutore lo svolge in ordine. Se il database non risponde, riprova.

**Scelta da rivedere con gli scambi tra giocatori:** un oggetto raccolto compare
subito nella borsa, senza aspettare la conferma del database. Se il server si
interrompe in quell'istante l'oggetto si perde, ma non si duplica.
