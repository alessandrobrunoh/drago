# Sito e API pubbliche: wiki e mercato

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-29

--------------------------------------------------------------------------------

## Overview

Il programma `apps/web` (`drago-web`) dà al sito i dati del gioco: la **wiki**,
presa dai cataloghi con cui è compilato, e i **mercati**, letti dal database del
gioco. È separato dal server di gioco, non esegue migrazioni e non scrive nel
database.

```
DATABASE_URL=postgres://... cargo run -p drago-web
```

| Variabile | Che cosa è | Se manca |
|---|---|---|
| `DATABASE_URL` | Il database PostgreSQL del gioco | Il programma non parte |
| `DRAGO_WEB` | Indirizzo e porta dove ascolta | `127.0.0.1:4800` |
| `DRAGO_SITE` | Cartella del sito compilato | `site/dist` |

Non cifra: deve raggiungerlo solo il programma che risponde in HTTPS.

Il database serve solo per i mercati. Il programma parte, e la wiki funziona,
anche se il database è fermo. SIGTERM e Ctrl+C lo chiudono dopo le richieste in
corso.

## Le pagine del sito

Il programma dà anche i file di `DRAGO_SITE`. Se la cartella non c'è, rispondono
solo le API e il log lo dice.

| Indirizzo | Risposta | Cache |
|---|---|---|
| `/app/...` | I file di Vite, con il contenuto nel nome. Se manca, `404` | Un anno, `immutable` |
| `/assets/...` | Immagini e caratteri, con nomi fissi. Se manca, `404` | Un'ora |
| Un file della cartella | Il file | `no-cache` |
| Ogni altro indirizzo fuori da `/api` | `index.html` con `200`: la pagina la sceglie il sito | `no-cache` |

Ogni risposta ha `Content-Security-Policy`, `X-Content-Type-Options: nosniff` e
`Referrer-Policy: same-origin`. La policy accetta solo file del sito stesso
(anche immagini `data:`) e attributi `style`.

## Regole comuni

*   Le risposte sono JSON con nomi in `snake_case`. I testi per le persone sono in
    italiano. Le `key` sono quelle dei cataloghi di `drago-content`.
*   Un valore che manca è `null`. Le liste ci sono sempre, anche vuote.
*   Un errore è `{"error": "<testo>"}` con lo stato HTTP giusto.
*   Le risposte sono compresse con gzip se chi chiede lo accetta.
*   Gli altri siti possono leggere wiki e mercati (CORS), solo con `GET`.

| Stato | Quando | Testo |
|---|---|---|
| 404 | Indirizzo, mercato o oggetto che non esiste | Non esiste |
| 429 | Troppe richieste dallo stesso indirizzo | Troppe richieste: riprova tra un minuto |
| 503 | Il database non risponde, o la richiesta dura più di 5 secondi | Il mercato non risponde: riprova tra poco |

La causa di un 503 va solo nel log.

## `GET /api/v1/wiki`

Tutto quello che c'è nel gioco. È scritta una volta, all'avvio.

```json
{
  "version": "44ee77b27afa13f5",
  "slots": [{"key": "weapon", "name": "Arma"}],
  "sources": [], "rarities": [], "categories": [],
  "items": [], "spells": [], "actors": [], "runes": [],
  "statuses": [], "dungeons": [], "npcs": [], "markets": []
}
```

*   `version` cambia quando cambiano i valori del gioco.
*   La risposta ha un `ETag`. Chi lo rimanda in `If-None-Match` riceve `304`
    senza corpo.
*   `dropped_by[].chance` di un oggetto è la probabilità di avere proprio quello,
    da 0 a 100. In `actors[].loot` è quella dell'intero gruppo.
*   `statuses` di una spell sono quelli che il suo testo nomina, con ogni runa.
    Quelli che una spell dà solo con il proprio codice non ci sono.
*   Il contenuto delle casse (drago, dungeon e casse piccole) non c'è: è scritto
    nelle regole del gioco, non nei cataloghi.

## `GET /api/v1/market/{market}`

Per ogni oggetto, il prezzo di vendita più basso e quello di acquisto più alto,
con i pezzi a quel prezzo, e l'ultimo prezzo pagato. Compaiono solo gli oggetti
con almeno una delle tre cose.

```json
{
  "market": "market",
  "name": "Mercato",
  "items": [{
    "item": "sword",
    "sell": {"price": 400, "quantity": 2},
    "buy": null,
    "last": {"price": 390, "at": "2026-12-28T18:04:11Z"}
  }]
}
```

## `GET /api/v1/market/{market}/{item}`

```json
{
  "market": "market",
  "item": "runic_sabre",
  "sell": [{"price": 900, "quantity": 1, "rarity": "good", "durability": 87,
            "rune": "fire", "rune_broken": false}],
  "buy": [{"price": 700, "quantity": 3}],
  "trades": [{"price": 800, "quantity": 1, "at": "2026-12-28T18:04:11Z"}]
}
```

*   `sell` va dal più economico, `buy` dal prezzo più alto. Le righe uguali sono
    sommate.
*   `trades` sono le ultime 50 vendite, dalla più recente.
*   Venditore, acquirente, chi ha creato l'oggetto e numero dell'ordine non escono
    mai.
*   Oggetti e rune che non sono più nel gioco si saltano.

## Limiti

*   **120 richieste al minuto** per indirizzo alle API; i file del sito non
    contano. L'indirizzo è l'ultimo di
    `x-forwarded-for`, scritto dal programma davanti; senza, è questo computer.
*   **5 secondi** di cache per ogni mercato e per ogni oggetto di un mercato. Una
    sola lettura alla volta per ciascuno: molti visitatori non pesano sul gioco.
*   **5 secondi** di tempo massimo per richiesta.
*   Al massimo **4 connessioni** al database, tutte in sola lettura.
