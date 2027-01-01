# Drago di Cenere

Gioco d'azione isometrico in pixel art, scritto in Rust con Bevy. Nome
provvisorio. Il progetto è descritto in [docs/designs/drago.md](docs/designs/drago.md).

## Avviare il gioco

```sh
cargo run --features dev       # sviluppo: ricompila più in fretta
cargo run --release            # versione finale
```

La prima compilazione di ciascuna versione dura 15-20 minuti su un Mac M1 e usa
circa 3 GB di RAM. Le successive ricompilano solo il gioco.

"Play" avvia una partita in solitaria, che non si salva.

## Giocare in più persone sullo stesso computer

Per le prove. Serve PostgreSQL (`brew install postgresql`).

```sh
eval "$(tools/database.sh start)"      # database di prova, nella cartella .postgres
cargo run -p drago-server              # server: resta acceso, Ctrl+C lo chiude
```

Poi, in un altro terminale, avvia il gioco una volta per ogni giocatore e scegli
"Online". La prima volta usa "Crea personaggio". `tools/database.sh stop` ferma
il database senza cancellare i personaggi.

Come funziona è descritto in [docs/designs/multiplayer.md](docs/designs/multiplayer.md).

## Sito e API in locale

Il sito (wiki, mercato e account) è in `site/`, e il programma `drago-web` dà i
suoi dati. Serve Node 22.22 o successivo. In un terminale:

```sh
eval "$(tools/database.sh start)"
cargo run -p drago-web                 # API su 127.0.0.1:4800
```

In un altro:

```sh
cd site
npm ci
npm run dev                            # il sito, con le API di drago-web
```

La wiki funziona anche senza database, ma la variabile `DATABASE_URL` deve
esserci. Le tabelle le crea il server di gioco: avvialo almeno una volta.
Indirizzi e limiti sono in [docs/designs/api.md](docs/designs/api.md).

La versione dimostrativa, senza server, si crea con `npm run build:demo` in
`site/`, dopo aver salvato `/api/v1/wiki` in `site/demo/wiki.json`. Il contenuto
di `site/dist-demo` va su GitHub Pages, sotto `/drago/`.

## Server pubblico

Servono una VPS Linux a 64 bit Intel o AMD, con Docker, e un nome di dominio:
l'IP non basta, perché il certificato HTTPS lo chiede Traefik, e Let's Encrypt
non gliene dà per gli indirizzi. Il server arriva già compilato, come immagine
su GitHub Packages (<https://github.com/alessandrobrunoh?tab=packages>): la
compila Komodo con `deploy/Dockerfile`, vedi "Con Komodo". Sulla VPS non si
compila niente.

Davanti al gioco c'è [Traefik](https://traefik.io), già acceso sulla VPS, che
risponde in HTTPS sul nome del gioco, passa il login al server e tutto il resto
al sito: la compose lo trova sulla rete `proxy` e usa il resolver `le` e l'entrypoint `websecure`. Se i
tuoi si chiamano diverso, cambia `TRAEFIK_ENTRYPOINT` e `TRAEFIK_RESOLVER` nelle
variabili dello Stack; la rete invece è scritta in `deploy/compose.yml`.

| Programma | Raggiungibile da fuori | Compito |
|---|---|---|
| Traefik | 80 e 443, TCP | Risponde al login e al sito in HTTPS, con il certificato del nome |
| Server | 4700, UDP | Mondo di gioco. Il suo traffico è già cifrato |
| Sito (`web`) | No, solo da Traefik | Pagine, wiki, mercato e account |
| PostgreSQL | No | Account, personaggi, oggetti |

1.  Fai puntare il nome alla VPS con un record DNS di tipo A. Se il gestore offre
    un proxy, come la nuvola arancione di Cloudflare, lascialo spento: il gioco
    non ci passa.
2.  Apri sulla VPS la porta 4700 in UDP. Le porte 80 e 443 sono già di Traefik.
3.  Sulla VPS prendi la cartella `deploy`, scrivi il nome e una password per il
    database, poi avvia tutto:

    ```sh
    git clone https://github.com/alessandrobrunoh/drago
    cd drago/deploy
    cp settings.example .env
    nano .env
    docker compose up -d
    docker compose logs -f server      # "i giocatori possono entrare da ..."
    ```

Il certificato HTTPS lo chiede e rinnova Traefik. Dopo un riavvio della VPS il
server riparte da sé.

*   **Aggiornare:** `docker compose pull`, poi `docker compose up -d`, scarica
    l'immagine nuova e la avvia. Chi gioca viene salvato e scollegato. Se
    cambiano le regole o i dati in rete, i giocatori hanno bisogno anche della
    nuova versione del gioco.
*   **Copia dei personaggi:** `docker compose exec -T database pg_dump -U drago
    drago > copia.sql`. Falla spesso e conservala fuori dalla VPS.
*   **Tornare alla versione precedente:** un server vecchio non parte se il
    database è già stato aggiornato, e rifiuta chi possiede oggetti che non
    conosce. Serve la copia fatta prima dell'aggiornamento: falla sempre, in
    particolare prima di `0002_horses.sql`, che dà un cavallo a chi già gioca, e di
    `0003_item_spells.sql`, che cambia come sono salvate le spell scelte.
*   **Attenzione:** `docker compose down -v` cancella tutti i personaggi.

### Con Komodo

Stessa cosa, gestita da [Komodo](https://komo.do): è lui che compila l'immagine,
la pubblica e tiene acceso il server. Su Komodo serve un accesso a `ghcr.io`
con un token di GitHub che possa scrivere i package (`write:packages`) e leggere
il repository, se è privato.

1.  **Build**: il repository, ramo `main`, cartella `.` e `deploy/Dockerfile`.
    Come nome dell'immagine `drago-server`, e come registry `ghcr.io` con
    l'account `alessandrobrunoh`. Compila circa quattro minuti. Il risultato è
    `ghcr.io/alessandrobrunoh/drago-server`, con i tag `latest` e il numero di
    versione: è quello che la compose scarica.
2.  **Seconda Build**, per il sito: come la prima, ma con
    `deploy/Dockerfile.web` e il nome `drago-web`. Falla prima del *Deploy*: senza
    la sua immagine la compose non parte.
3.  **Stack**: lo stesso repository, cartella `deploy`, file `compose.yml`. Nelle
    variabili dello Stack scrivi `DRAGO_DOMAIN` (il nome, senza `https://`) e
    `DATABASE_PASSWORD`, come nel file `.env`. A ogni *Deploy* Komodo scarica
    le immagini e riavvia ciò che è cambiato.

Se il package su GitHub Packages è privato, lo stesso accesso a `ghcr.io` serve
anche al server Komodo per scaricarlo.

## Mandare il gioco agli altri

Il gioco preparato così conosce già l'indirizzo del server. Chi lo riceve apre lo
zip, avvia il programma, preme "Online" e crea il personaggio.

*   **Mac con Apple Silicon:** su un Mac, `tools/package.sh game
    https://gioco.example.it` crea `dist/drago-mac.zip`. Sui Mac con processore
    Intel non si apre.
*   **Windows:** con Rust installato, in Git Bash, `tools/package.sh game
    https://gioco.example.it` crea `dist/drago-windows.zip`.
*   **Linux a 64 bit:** con Rust, `zip` e `libasound2-dev` installati, lo stesso
    comando crea `dist/drago-linux.zip`. Si apre solo sui sistemi recenti almeno
    quanto quello su cui è stato preparato: da GitHub, Ubuntu 24.04.
*   **Tutti e tre, da GitHub:** si preparano da soli a ogni push su `main` che
    cambia il gioco, già collegati al server pubblico,
    `https://gioco.alessandrobrunoh.it`. In "Actions", "Gioco per i giocatori",
    apri l'ultima esecuzione riuscita e scarica in fondo `drago-mac.zip`,
    `drago-windows.zip` o `drago-linux.zip`. Serve un account GitHub, e dopo 90
    giorni gli zip spariscono. Per un altro server, avvialo a mano con "Run
    workflow" e scrivi l'indirizzo.

Il server va aggiornato dallo stesso commit del gioco: se regole o contenuti sono
diversi, rifiuta chi entra.

Il programma non è firmato, quindi la prima volta il sistema avvisa. Su Mac: prova
ad aprirlo, poi Impostazioni di Sistema, Privacy e sicurezza, "Apri comunque". Su
Windows: "Ulteriori informazioni", poi "Esegui comunque". Su Linux non avvisa:
il programma da avviare è `drago`, nella cartella dello zip.

## Comandi

| Comando | Azione |
|---|---|
| Clic destro | Cammina. Tenuto premuto, segue il mouse. Annulla una spell in mira |
| Clic destro su un nemico | Lo seleziona, lo insegue e lo attacca con l'arma finché cade |
| Clic sinistro su un personaggio | Lo seleziona: volto, nome, vita, mana ed effetti compaiono accanto ai tuoi |
| Due clic sinistri su un nemico | Lo attacca. Nelle impostazioni ne può bastare uno |
| Spazio | Attacca il nemico selezionato, o quello più vicino al mouse |
| Q, W, E | Spell dell'arma. Vanno su chi è selezionato, se il mouse non è su un altro |
| R, D, F | Spell di elmo, armatura e scarpe. Il mouse sopra un'icona dice che cosa fa la spell |
| 1, 2 | Beve la pozione e mangia il cibo indossati, nelle due caselle dopo F. Il clic destro su una pozione o un cibo nella borsa lo mette nel suo slot, al massimo 10 pezzi |
| Alt con il tasto di una spell | La lancia subito su se stessi, o ai propri piedi |
| Y | Ispeziona chi è selezionato, o chi è sotto il mouse: vita, effetti e, per i nemici, difese e spell; per i giocatori, ciò che indossano e le spell scelte. Nei dungeon dice solo vita e arma |
| A | Chiama la cavalcatura e sale in sella. Premuto di nuovo, scende |
| Clic sinistro sulla propria cavalcatura a terra | Risale in sella in un secondo, finché si è nel suo cerchio. Un'icona sopra l'animale lo ricorda; è grigia quando non si può salire |
| Clic sinistro | Apre la cassa o una sacchetta, lancia la spell in mira |
| Clic sinistro su un artigiano, un mercante o sul Deposito | Si avvicina e apre la sua finestra. Vale anche il destro |
| Clic sinistro su un albero o un masso | Si avvicina e raccoglie, finché ci sono pezzi. Camminare o lanciare una spell interrompe |
| Mouse fermo su un albero o un masso | Dice che cosa dà, quanti pezzi restano e se manca l'attrezzo |
| Rotella, o due dita sul trackpad | Avvicina e allontana la telecamera |
| S | Si ferma e annulla il lancio |
| I | Inventario |
| N | Mappa di tutto il mondo. La rotella ingrandisce, trascinando ci si sposta. Il clic destro mette un segnaposto, che si vede anche sulla mappa piccola finché si arriva; un altro clic lo toglie. Finché è aperta spell e attacchi non partono |
| Invio | Apre la chat e manda il messaggio. Con la chat aperta, TAB cambia canale. Da soli serve per i comandi |
| TAB | Online, tenuto premuto: chi sta giocando, o i risultati della battaglia |
| Esc | Annulla la mira, chiude le finestre, apre le impostazioni, da dove si torna al menu |

Le impostazioni hanno tre schede:

*   **Gioco:** come partono le spell da mirare, cioè appena si preme il tasto,
    lasciandolo (predefinito) o confermando con un clic. Poi mira assistita, mira al
    selezionato e numeri dei danni.
*   **Tasti:** l'elenco dei comandi. Un clic su un tasto, poi quello nuovo, lo cambia.
    Se era già usato, le due azioni si scambiano. Esc e Invio sono fissi. I tasti
    scritti nella tabella sono quelli di partenza.
*   **Audio e schermo:** volumi, silenzio con un'altra finestra davanti, scossa,
    schermo intero, fotogrammi al secondo e ping.

Il gioco ricorda le scelte, la distanza della telecamera e il nome dell'ultimo
accesso online. Mai la password.

In chat `/aiuto` elenca i comandi, `/invite Nome` invita nel gruppo e `/leave` lo
lascia; le frecce su e giù richiamano i messaggi già scritti. Si invita anche con il
pulsante che compare accanto a un giocatore selezionato.

Per provare il gioco, `/spawn` riporta alla partenza e `/spawn goblin 3` crea tre
goblin, che non lasciano oggetti e se ne vanno dopo cinque minuti. Un nome sbagliato
risponde con l'elenco dei nemici. Da soli funziona sempre; un server lo permette solo
con `DRAGO_TEST_COMMANDS=1`.

La finestra del gruppo mostra le persone e la loro vita: si trascina dove si vuole e
il gioco ricorda il posto. Un clic su un nome seleziona quel compagno, un altro lo
lascia. Una spell per alleati lanciata con il mouse su un nome va a lui. I compagni
fuori dallo schermo hanno il nome sul bordo entro 30 caselle, quello scelto a
qualunque distanza.

Il pulsante "Arena", in alto a destra, mette in coda per "Cattura i punti" e apre la
sala d'attesa: lì si sceglie la squadra e si dice quando si è pronti. Quando lo sono
tutti, con almeno una persona per squadra, si parte dopo 10 secondi. Una partita
dura al massimo 10 minuti.

La partita comincia in città, dove nessuno può ferire o essere ferito. Ci sono due
artigiani: Oreste crea gratis qualsiasi oggetto, rune comprese, Bruna chiede i
materiali della ricetta. Legno, pietra e metallo si raccolgono da alberi e massi. Quelli di tier 1
anche a mani nude: ascia, mazzuolo e piccone fanno più in fretta, ognuno con il suo
materiale. Per il tier 2 serve l'attrezzo giusto almeno di tier 1, per il tier 3
almeno di tier 2.
Gli alberi giganti non si tagliano. Più ci si avvicina al drago, più alto è il tier
dei materiali e degli oggetti che se ne ricavano. Le scaglie del drago stanno solo
nella sua cassa.

Vicino al centro della città c'è il Deposito, una cassa con 48 posti dove ognuno
trova solo i propri oggetti. Ciò che è lì resta anche dopo la morte. Si apre sulla
sinistra dello schermo, con la borsa a destra. Con Maiusc + clic un oggetto passa
dalla borsa al Deposito e viceversa, e "Deposita materiali" svuota la borsa dai
materiali. Il campo "Cerca" e i filtri scuriscono nella scheda ciò che non
corrisponde.

I nemici lasciano a terra una sacchetta con Gold e oggetti. Resta 3 minuti, e chi
arriva prima prende: con il clic destro o Maiusc + clic un oggetto alla volta, o
tutto insieme con "Prendi tutto". I Gold sono la valuta del gioco: un personaggio nuovo ne ha 1000, e
si leggono nell'inventario.

Chi muore fuori dalla città lascia a terra tutto ciò che porta, cavalcatura compresa, e
chiunque può prenderlo. Conserva i Gold e ciò che è nel Deposito. Dopo 3 secondi torna in
città, e se non ha armi riceve una Spada di legno. Tullio, vicino alla porta est, vende
cavalli a 200 Gold. Nelle battaglie sull'isola non si perde niente.

Online i giocatori comprano e vendono nei due mercati della città. Ezio, al centro, e
Livia, vicino alla porta sud, aprono il Mercato; Corvo, a ovest, il Mercato nero. Si
compra e si vende subito al prezzo che c'è, oppure si mette un ordine e si aspetta: vale
30 giorni, anche mentre non si gioca. Ciò che arriva da un ordine si prende nella scheda
"Ritiri". Chi vende paga una fee, più bassa lontano dal centro, e la finestra mostra
sempre quanto riceverà.

Sulle alture si sale dalle scale. Le pareti fermano chi cammina e i colpi
ravvicinati, non frecce e magie.

Le spell costano mana, tranne quasi tutte le Q. Il mana torna da solo, più in
fretta fuori dal combattimento. L'attacco automatico non ne costa. In
combattimento non si cambiano spell ed equipaggiamento. Dopo 10 secondi senza
colpi torna da sola anche la vita.

Le armi sono tre: Spada, Arco e Bastone da mago, ognuna con cinque spell. Per la Q e la
W se ne sceglie una fra due, la E è una sola. La runa montata sull'arma cambia le sue
spell e decide il ruolo: Fuoco fa danno, Pietra difende e controlla, Sacra cura, Arcana
dà scudi e indebolisce i nemici. Elmo, armatura e scarpe sono uguali per tutti:

| Tasto | Pezzo | Spell |
|---|---|---|
| R | Elmo | Scudo vitale, Purificazione o Concentrazione |
| D | Armatura | Bolla protettiva |
| F | Scarpe | Capriola o Corsa |

Chi comincia ha elmo, armatura e scarpe di tier 1, un cavallo, una Spada e un Arco con la
runa del Fuoco e un Bastone da mago con la runa Sacra.

I nemici attaccano chi li minaccia di più, con danni e cure. Le spell con la runa della
Pietra li minacciano molto di più, così un tank li tiene su di sé. Un "!" rosso sta sopra
i nemici che attaccano te.

In sella si corre e i colpi li prende l'animale, che ha una vita sua. Le spell
dell'equipaggiamento non ci sono: solo il cucciolo di Vharok ha le proprie. Chi
scende vede un cerchio: finché resta dentro, l'animale lo aspetta e A lo fa
risalire in un secondo. Fuori dal cerchio l'animale va via e bisogna chiamarlo da
capo. In combattimento si scende ma non si sale. Il cavallo c'è dall'inizio, il
lupo di brina lo lasciano di rado i nemici, il cucciolo sta a volte nella cassa del
drago.

La borsa ha 64 posti, e "Ordina" unisce i mucchi e la mette in ordine. Nell'inventario
gli oggetti si trascinano. Un clic destro li indossa o li toglie, Maiusc + clic li
sposta nell'altra finestra aperta, Ctrl + clic divide un mucchio, un clic sinistro
mostra la scheda. Lì si scelgono le spell: Q, W ed E dell'arma e
quella di elmo, armatura e scarpe. La scelta resta nell'oggetto. Il pulsante "i"
apre le statistiche, con la provenienza di ogni valore. Per distruggere un oggetto
lo si trascina fuori dalla finestra: il gioco chiede conferma, poi l'oggetto è
perso.

Sotto il proprio volto, sotto quello di chi è selezionato e sotto la barra del
drago ci sono le icone degli effetti: bordo rosso per i debuff, verde per i buff,
grigio se non si possono togliere. Con il mouse sopra si leggono i dettagli.

Armi, rune e spell, con tutti i numeri, sono in
[docs/designs/arsenal.md](docs/designs/arsenal.md). Le regole del combattimento sono in
[docs/designs/combattimento.md](docs/designs/combattimento.md). Città, creazione degli
oggetti e raccolta sono in [docs/designs/city.md](docs/designs/city.md).

## Com'è diviso il codice

| Cartella | Contenuto |
|---|---|
| `apps/client`, `apps/server` | I due programmi del gioco: solo l'avvio, più immagini e suoni |
| `apps/web` | Il programma del sito: API di wiki, mercato e account |
| `site` | Il sito, in React |
| `crates/macros` | Gli attributi `#[item]`, `#[spell]` e gli altri |
| `crates/content` | Oggetti, ricette, spell, stati, personaggi, artigiani e comandi della chat |
| `crates/rules` | Le regole, uguali per server e partita in solitaria |
| `crates/client` | Disegno, interfaccia, suoni, comandi, collegamento al server |
| `crates/server` | Accessi, personaggi salvati, database |
| `tools` | Programmi che creano immagini e suoni, e che preparano le copie da mandare |

## Dove cambiare le cose

| File | Contenuto |
|---|---|
| `crates/content/src/spells` | Le spell, un file ciascuna |
| `crates/content/src/statuses` | Buff e debuff |
| `crates/content/src/items` | Gli oggetti, un file ciascuno con i suoi tre tier e la ricetta |
| `crates/content/src/items/materials` | Ciò che serve per creare |
| `crates/content/src/items/tools` | Gli attrezzi per raccogliere |
| `crates/content/src/npcs` | Nome e mestiere di artigiani, mercanti e stalliere, con i prezzi fissi |
| `crates/content/src/markets` | I mercati, con le loro fee |
| `crates/content/src/commands` | I comandi della chat |
| `crates/content/src/actors` | Statistiche, attacco automatico e spell di giocatore, nemici e drago |
| `crates/rules/src/config.rs` | Mappa, tempi della ricomparsa, probabilità, limiti, tempi della raccolta, valori delle battaglie |
| `crates/rules/src/world/city.rs` | Forma della città, posizione di porte, edifici e artigiani |
| `crates/rules/src/world/sources.rs` | Che cosa si raccoglie da ogni casella, quante vene e quanti alberi giganti |
| `crates/rules/src/world/island.rs` | Forma dell'isola, posizione di basi, torri, bastione e muri |
| `crates/rules/src/world/mountains.rs` | Quante montagne ci sono, dove, quanto larghe e alte |
| `crates/client/src/render/cover.rs` | Quanto diventa trasparente ciò che copre qualcuno |

Altezze, scale e trasparenza sono descritte in
[docs/designs/heights.md](docs/designs/heights.md).

Chi cambia la mappa, la città o ciò che si raccoglie cambia anche `PROTOCOL`, in
`crates/rules/src/net.rs`: client e server calcolano la mappa da soli.

### Aggiungere un oggetto, una spell o un nemico

Ogni contenuto è una struct con un attributo che ne contiene i valori:

```rust
use drago_macros::item;

#[item(
    key = "runic_sabre",
    name = "Spada",
    weight = 4.0,
    tier = 1,
    slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 40.0, 1.0).reaching(3.0),
    spells = [[RunicStrike, RunicSpin], [RunicOverhead, RunicDance], [RunicHush]],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct RunicSabre {}

#[item(key = "runic_sabre_2", tier = 2, like = RunicSabre, attack = melee(Physical, 48.0, 1.0).reaching(3.0), damage = 0.08, healing = 0.08)]
pub struct RunicSabre2 {}
```

Un'arma ha tre gruppi di spell, per Q, W ed E: il giocatore ne sceglie una per
gruppo. Con `like` un tier copia dal primo tutto ciò che non scrive.

1.  Crea il file nella cartella giusta e la sua riga `pub mod` nel `mod.rs`
    accanto. Gli attributi sono `#[item]`, `#[material]`, `#[tool]`, `#[spell]`,
    `#[buff]`, `#[debuff]`, `#[enemy]`, `#[player]`, `#[npc]`, `#[market]` e
    `#[command]`.
2.  Compila: gli errori dicono che cosa manca, per esempio il suono di una spell
    o un'immagine. Le immagini si aggiungono in `tools/atlas`, con il nome della
    struct.
3.  Decidi dove compare. Un nemico va nei gruppi di
    `crates/rules/src/world/generate.rs`; un oggetto nel `loot` di un nemico, o in
    `ItemId::PLATE`, in `crates/content/src/items/mod.rs`, per la cassa. Se ha una
    ricetta è già nel menu degli artigiani.
4.  Aggiungi la `key` di un oggetto all'elenco di `crates/content/tests/published.rs`.

**Comandi della chat.** Nome, altri nomi e aiuto stanno in `#[command]`, ciò che fa
il comando nel `match` di `crates/rules/src/social/commands.rs`. Finché manca lì, non
compila. `/aiuto` lo elenca da solo. Con `is_test = true` serve il permesso del
server.

**Ricette.** `recipe` si scrive sul primo tier, e `like` la copia sugli altri. `Wood`,
`Stone` e `Ore` sono legno, pietra e metallo dello stesso tier dell'oggetto; ogni
altro nome è un materiale preciso, uguale in tutti i tier. Gli ingredienti sono al
massimo quattro. Senza `recipe` l'oggetto non si può creare.

**Attrezzi e materiali.** Un attrezzo dice che cosa raccoglie più in fretta con
`gathers`. Un materiale che si raccoglie dice da dove viene con `source`: ce n'è uno
solo per ogni origine e tier, quindi i nuovi non hanno né `source` né `tier`, come la
scaglia, e vanno messi dove si trovano, per esempio nella cassa.

`needs_tool` è il tier minimo dell'attrezzo che serve per raccogliere quel materiale;
se manca, bastano le mani. Deve essere più basso del tier del materiale, altrimenti la
compilazione si ferma: un attrezzo si crea con materiali del suo stesso tier.

```rust
#[tool(
    key = "axe",
    name = "Ascia",
    tier = 1,
    gathers = Wood,
    recipe = [(Wood, 3), (Stone, 3)],
)]
pub struct Axe {}

// Serve un'ascia di tier 1 o superiore.
#[material(
    key = "dark_wood",
    name = "Legno scuro",
    tier = 2,
    source = Wood,
    needs_tool = 1,
)]
pub struct DarkWood {}

#[material(key = "dragon_scale", name = "Scaglia di drago")]
pub struct DragonScale {}
```

Dopo la pubblicazione la `key` di un oggetto non si cambia e non si cancella:
il server rifiuta i personaggi che possiedono un oggetto che non conosce. Se
cambia un valore, chi gioca online ha bisogno della nuova versione del gioco.

Il perché di queste scelte è in [docs/designs/content.md](docs/designs/content.md).

## Controlli

```sh
cargo test --workspace --features dev
cargo clippy --workspace --all-targets --features dev -- -D warnings
cargo fmt --all --check
cargo run --features dev --example snapshot    # foto delle scene in target/snapshots
cargo run --features dev --example spells      # foto di ogni spell in target/spells
cargo run --features dev --example trailer     # video del gioco in target/trailer.mp4
```

I test usano un PostgreSQL temporaneo, creato e cancellato da loro.

Per rifare solo alcune scene si scrivono la cartella e i nomi, per esempio
`cargo run --features dev --example snapshot -- target/snapshots bubble runic_fan runic_dance`.
`spells` fa un foglio per ogni spell d'arma, con una colonna per runa (Pietra, Fuoco,
Sacra, Arcana) e una riga per ogni momento. Dopo la cartella accetta una parte del nome:
`cargo run --features dev --example spells -- target/spells meteor`.

Il video richiede `ffmpeg`. Per rifarne solo una parte:
`cargo run --features dev --example trailer -- target/drago.mp4 dragon`.

## Grandi scontri da guardare

Venti contro venti, con Spada, Arco e Bastone da mago e le stesse squadre dalle due
parti: in ciascuna 5 tank (2 che ingaggiano e 3 che difendono), 4 che curano, 3
di supporto e 8 che fanno danni. Gli ingaggi si alternano, circa uno ogni 30
secondi: una parte entra, l'altra risponde con le difese. Si può scegliere anche
50 o 100 per parte, ma sono tarati solo i 20.

```sh
cargo run --features dev --example clash -- 20                  # guarda
cargo run --features dev --example clash -- 20 --seed 7         # un'altra battaglia
cargo run --features dev --example clash -- 20 --play           # ci giochi anche tu
cargo run --features dev --example clash -- 20 --pictures target/clash    # solo foto
cargo run --features dev --example clash -- 20 --numbers 20               # solo conti
cargo run --features dev --example clash -- 20 --frames                   # tempo di ogni fotogramma
```

Tutti hanno l'equipaggiamento di tier 3. Le difese degli ingaggi sono la Bolla
protettiva, che hanno tutti, lo Scudo vitale, la Purificazione e la Capriola. Chi porta
che cosa è in [docs/designs/arena3d.md](docs/designs/arena3d.md#composizione-di-una-squadra-di-20).

`--numbers` scrive danni, cure, scudi e morti di ogni ruolo e, ingaggio per
ingaggio e in media, chi è stato preso, chi è caduto e chi è stato abbattuto in
un colpo solo (per ruolo), e quanto è stata usata ogni difesa. Con `--from N` si
parte dal seme N e l'ultima riga (`TOTALE`) porta solo somme, da aggiungere tra
più conti lanciati insieme su semi diversi.

Mentre si guarda:

| Tasto | Cosa fa |
| --- | --- |
| `1` `2` `3` | ricomincia con 20, 50 o 100 per parte |
| `R` | ricomincia con un altro seme |
| `Spazio` | pausa |
| `-` `+` (o `,` `.`) | velocità: 0,25x, 0,5x, 1x, 2x |
| `M` | accende o spegne il rallentatore agli ingaggi |
| `WASD`, frecce, tasto centrale | sposta la visuale |
| rotella | avvicina o allontana |
| `C` | ridà la visuale alla regia |
| `H` | nasconde il pannello |
| `G` | allo schieramento, prendi il posto di un tank azzurro |
| `Esc` | esce |

Quando giochi valgono i comandi normali; `F1` torna a guardare e `F5`
ricomincia.

## Modelli 3D

Personaggi, creature, armi, natura, edifici e terreno sono fatti dal codice di
`tools/models`, con Three.js: sculture dipinte sui punti, senza immagini, alleggerite
prima di scriverle. Il gioco legge i file che ne escono, in
`apps/client/assets/models` e `apps/client/assets/ground`. Serve Node 22.22 o
successivo.

```sh
cd tools/models
npm install
npm run models                         # tutti: qualche minuto
npm run models -- tank sabre           # solo questi
npm run models -- --full tank sabre    # gli eroi interi, per i ritratti, in `full`
npm run ground                         # l'immagine del terreno: un minuto
```

Per guardarli da vicino, con `python3 -m http.server` dalla cartella del progetto,
si apre `tools/models/view.html?model=tank` nel browser. Il progetto è in [docs/designs/arena3d.md](docs/designs/arena3d.md).

## Interfaccia e figure piatte

Le immagini in `apps/client/assets/atlas` sono create da `tools/atlas`, un progetto separato:

```sh
cargo run --manifest-path tools/atlas/Cargo.toml
```

Ogni soggetto è disegnato dal codice finché non c'è un'immagine che lo
sostituisce in `art/source`. Nomi, misure e richieste per generare le immagini
sono in [art/prompts.md](art/prompts.md).

Le icone e le rune sono dipinte. Una pagina con Three.js le scolpisce, le illumina e ne
scrive una per file in `art/icons`; poi `tools/atlas` le mette in `icons.png` e
`runes.png`. Per rifarle servono Chrome e tre armi intere in `tools/models/full`:

```sh
cd tools/models
npm run models -- --full sabre longbow rod   # solo se in `full` non ci sono
npm run icons                      # tutte: due minuti
npm run icons -- Slash statuses/   # solo quelle con questi testi nel nome
cd ../..
cargo run --manifest-path tools/atlas/Cargo.toml
```

Che cosa mostra ogni icona è scritto in `tools/models/icons`: `spells.js`,
`statuses.js`, `items.js` e `runes.js`. I nomi e il loro ordine vengono ancora dai
disegni di `tools/atlas`: una spell nuova ha bisogno di tutti e due. Se manca
l'immagine dipinta, il gioco mostra il disegno. I ritratti (`portraits.png`) e l'immagine iniziale
(`title.png`) sono fotografie dei modelli 3D: come rifarle è scritto in
`tools/models/portraits.html`.

Il metallo di finestre, pulsanti, barre e cornici è in `apps/client/assets/ui`:
un'immagine per tema, `bronze.png` per Cuoio e `iron.png` per Ferro, con i pezzi negli
stessi posti. La calcola `tools/models/interface.js`; dove va ogni pezzo è scritto in
`crates/client/src/ui/skin.rs`. Per rifarle, con `python3 -m http.server 8123` dalla
cartella del progetto:

```sh
sh tools/models/shot.sh apps/client/assets/ui/bronze.png 'interface.html?metal=bronze' 1024,512
sh tools/models/shot.sh apps/client/assets/ui/iron.png 'interface.html?metal=iron' 1024,512
```

I caratteri sono Asap e Asap Condensed, con licenza OFL: i testi sono in
`apps/client/assets/fonts`. Il sito usa ancora Jersey, in `tools/site/assets`.

## Suoni

I file in `apps/client/assets/sounds` sono calcolati da `tools/sounds`, un altro progetto
separato. Non usa registrazioni né librerie:

```sh
cargo run --release --manifest-path tools/sounds/Cargo.toml
```
