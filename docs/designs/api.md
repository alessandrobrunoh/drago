# Sito e API: wiki, mercato e account

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-29

--------------------------------------------------------------------------------

## Overview

Il programma `apps/web` (`drago-web`) dà al sito i dati del gioco: la **wiki**,
presa dai cataloghi con cui è compilato, i **mercati**, letti dal database del
gioco, e gli **account**, gli stessi del gioco. È separato dal server di gioco,
non esegue migrazioni e nel database scrive solo per gli account.

```
DATABASE_URL=postgres://... cargo run -p drago-web
```

| Variabile | Che cosa è | Se manca |
|---|---|---|
| `DATABASE_URL` | Il database PostgreSQL del gioco | Il programma non parte |
| `DRAGO_WEB` | Indirizzo e porta dove ascolta | `127.0.0.1:4800` |
| `DRAGO_SITE` | Cartella del sito compilato | `site/dist` |

Non cifra: deve raggiungerlo solo il programma che risponde in HTTPS.

Il database serve per mercati e account. Il programma parte, e la wiki funziona,
anche se il database è fermo. SIGTERM e Ctrl+C lo chiudono dopo le richieste in
corso.

La pagina `/documentazione-api` del sito (`site/src/docs`) spiega wiki e mercati
a chi li vuole leggere da fuori. Se qui cambia un campo, un limite o un errore,
va cambiata anche quella.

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
con i pezzi a quel prezzo, l'ultimo prezzo pagato e le statistiche delle vendite.
Compaiono solo gli oggetti con almeno una tra `sell`, `buy` e `last`.

```json
{
  "market": "market",
  "name": "Mercato",
  "items": [{
    "item": "runic_sabre",
    "sell": {"price": 400, "quantity": 2},
    "buy": null,
    "last": {"price": 390, "at": "2026-12-28T18:04:11Z"},
    "on_sale": 7,
    "wanted": 0,
    "day": {"trades": 4, "quantity": 5, "turnover": 1950, "average": 390,
            "low": 380, "high": 400},
    "week": {"trades": 20, "quantity": 31, "turnover": 12000, "average": 387.1,
             "low": 350, "high": 420},
    "change": 2.6,
    "spark": [380, 382, null, 385, 390, 388, 390]
  }]
}
```

*   I prezzi sono in Oro per un pezzo, gli orari in UTC.
*   `on_sale` e `wanted` sono tutti i pezzi negli ordini di vendita e di acquisto,
    a qualsiasi prezzo.
*   `day` e `week` sono le ultime 24 ore e gli ultimi 7 giorni fino ad adesso,
    `null` se non si è venduto nulla. `turnover` è l'Oro scambiato, `average` è
    `turnover / quantity` con 2 decimali.
*   `change` è la percentuale, con 1 decimale, dell'ultimo prezzo rispetto
    all'ultimo pagato prima di 24 ore fa, per quanto vecchio. È `null` senza una
    vendita nelle ultime 24 ore o senza una precedente.
*   `spark` è il prezzo medio di ognuno degli ultimi 7 blocchi di 24 ore, dal più
    vecchio, `null` dove non si è venduto nulla.
*   `day`, `week`, `change` e `spark` possono essere indietro di 60 secondi
    rispetto al resto.
*   **Le vendite non registrano rarità, usura né runa**: medie, minimi e massimi
    li mescolano, e per l'equipaggiamento le pagine lo dicono.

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

## `GET /api/v1/market/{market}/{item}/history`

Le vendite di un oggetto nel tempo, per i grafici.

```json
{
  "market": "market",
  "item": "runic_sabre",
  "hours": [{"at": "2026-12-28T18:00:00Z", "average": 388.5, "low": 380,
             "high": 400, "quantity": 5, "trades": 4}],
  "days": [{"at": "2026-12-28T00:00:00Z", "average": 388.5, "low": 380,
            "high": 400, "quantity": 5, "trades": 4}]
}
```

*   `hours` sono le ore UTC degli ultimi 7 giorni (quella in corso e le 167
    precedenti), `days` i giorni UTC degli ultimi 365 (oggi e i 364 precedenti).
    Dal più vecchio, e solo quelli con almeno una vendita.
*   `average`, `low`, `high`, `quantity` e `trades` sono come in `day` e `week`
    del riepilogo.
*   Come nel riepilogo, rarità, usura e runa sono mescolate.

## Account

Sono gli stessi del gioco: chi si registra sul sito entra in partita con nome e
password, e al contrario. Solo le pagine del sito possono usare questi indirizzi:
non c'è CORS, e ogni risposta ha `Cache-Control: no-store`.

| Richiesta | Corpo | Risposta |
|---|---|---|
| `POST /api/v1/account/register` | `{"name","password"}` | `200` Account e cookie |
| `POST /api/v1/account/login` | `{"name","password"}` | `200` Account e cookie |
| `POST /api/v1/account/logout` | `{}` | `204`, toglie il cookie anche se la sessione è già finita |
| `POST /api/v1/account/logout-all` | `{}` | `204`, chiude tutte le sessioni |
| `POST /api/v1/account/password` | `{"current","new"}` | `204`, chiude le altre sessioni |
| `GET /api/v1/account` | | `200` Account |

```json
{
  "name": "Anna",
  "gold": 1000,
  "fame": 0,
  "health": null,
  "worn": [{"slot": "weapon", "item": "wooden_sword",
            "spells": ["runic_strike", "runic_overhead", "runic_hush"],
            "rune": null, "rune_broken": false, "rarity": "normal",
            "durability": 100}]
}
```

*   Nome e password seguono le regole del gioco: da 3 a 16 lettere, cifre o `_`,
    e almeno 8 caratteri.
*   `health` è `null` quando è piena. `durability` va da 1 a 100.
*   Il server di gioco salva ogni tanto: **Fama e vita possono essere indietro di
    30 secondi**.
*   Una password persa non si recupera.

### Sessioni

Il cookie `__Host-drago` (`HttpOnly`, `Secure`, `SameSite=Lax`, 30 giorni)
contiene 32 byte casuali. Il database ne tiene solo lo SHA-256, nella tabella
`web_sessions`. La crea il server di gioco: finché non è aggiornato, questi
indirizzi rispondono `503`. Le sessioni scadute si cancellano a ogni accesso o registrazione.

### Richieste che scrivono

Ogni `POST` deve avere `Content-Type: application/json`, al massimo 1 KB, e un
`Origin` con lo stesso nome e la stessa porta di `Host`.

| Stato | Quando |
|---|---|
| 400 | Nome o password contro le regole, o richiesta non valida |
| 401 | Nome o password sbagliati, o nessuna sessione valida |
| 403 | Password attuale sbagliata, oppure `Origin` mancante o di un altro sito |
| 409 | Nome già preso |
| 413 | Più di 1 KB |
| 415 | Non è JSON |
| 429 | Troppi tentativi |
| 503 | Il database non risponde |

### Limiti degli account

Gli stessi del gioco, per indirizzo: **10 accessi al minuto** (il cambio password
conta come un accesso) e **10 account nuovi all'ora**. Si controllano al massimo
2 password alla volta. Un nome che non esiste e una password sbagliata hanno la
stessa risposta e lo stesso tempo.

## Limiti

*   **120 richieste al minuto** per indirizzo alle API; i file del sito non
    contano. L'indirizzo è l'ultimo di
    `x-forwarded-for`, scritto dal programma davanti; senza, è questo computer.
*   **5 secondi** di cache per ogni mercato e per ogni oggetto di un mercato,
    **60 secondi** per le statistiche di un mercato e per la storia di un oggetto.
    Una sola lettura alla volta per ciascuno: molti visitatori non pesano sul gioco.
*   **5 secondi** di tempo massimo per richiesta.
*   Al massimo **4 connessioni** al database in sola lettura, per i mercati, e
    **2** che possono scrivere, per gli account.
