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

## Comandi

| Comando | Azione |
|---|---|
| Clic destro | Cammina. Tenuto premuto, segue il mouse. Annulla una spell in mira |
| Clic su un nemico | Lo insegue e lo attacca con la spell Q finché cade |
| Q, W, E | Spell dell'arma |
| R, D, F | Spell di elmo, armatura e scarpe. Partono subito, anche camminando |
| Clic sinistro | Apre la cassa, raccoglie un oggetto, lancia la spell in mira |
| S | Si ferma e annulla il lancio |
| I | Inventario |
| Esc | Annulla la mira, chiude le finestre, apre le impostazioni |

Nelle impostazioni si sceglie come partono le spell da mirare: con un clic,
lasciando il tasto (predefinito) o appena lo si preme. Ci sono anche mira
assistita, volumi, scossa dello schermo, numeri dei danni e schermo intero.

Nell'inventario gli oggetti si trascinano. Un clic destro li indossa o li toglie,
un clic sinistro mostra la scheda. Lì si sceglie la spell di elmo, armatura e
scarpe.

## Dove cambiare le cose

| File | Contenuto |
|---|---|
| `src/combat/spells.rs` | Tutte le spell |
| `src/items/catalog.rs` | Tutti gli oggetti |
| `src/actors/mod.rs` | Vita, potenza, velocità e spell di nemici e drago |
| `src/config.rs` | Mappa, tempi della ricomparsa, probabilità, limiti |

## Controlli

```sh
cargo test --features dev
cargo clippy --all-targets --features dev -- -D warnings
cargo fmt --check
cargo run --features dev --example snapshot    # foto delle scene in target/snapshots
```

## Grafica

Le immagini in `assets/atlas` sono create da `tools/atlas`, un progetto separato:

```sh
cargo run --manifest-path tools/atlas/Cargo.toml
```

Ogni soggetto è disegnato dal codice finché non c'è un'immagine che lo
sostituisce in `art/source`. Nomi, misure e richieste per generare le immagini
sono in [art/prompts.md](art/prompts.md).

Il carattere è Jersey 10, con licenza OFL (`assets/fonts/OFL.txt`).

## Suoni

I file in `assets/sounds` sono calcolati da `tools/sounds`, un altro progetto
separato. Non usa registrazioni né librerie:

```sh
cargo run --release --manifest-path tools/sounds/Cargo.toml
```
