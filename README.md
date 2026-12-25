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
| Q, W, E | Spell dell'arma |
| R, D, F | Spell di elmo, armatura e scarpe |
| Clic sinistro | Lancia la spell in mira, apre la cassa, raccoglie un oggetto |
| I | Inventario |
| Esc | Annulla la mira e chiude le finestre |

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
cargo run --features dev --example trailer     # video del gioco in target/trailer.mp4
```

Il video richiede `ffmpeg`. Per rifarne solo una parte:
`cargo run --features dev --example trailer -- target/drago.mp4 dragon`.

## Grafica

Le immagini in `assets/atlas` sono create da `tools/atlas`, un progetto separato:

```sh
cargo run --manifest-path tools/atlas/Cargo.toml
```

Ogni soggetto è disegnato dal codice finché non c'è un'immagine che lo
sostituisce in `art/source`. Nomi, misure e richieste per generare le immagini
sono in [art/prompts.md](art/prompts.md).

Il carattere è Jersey 10, con licenza OFL (`assets/fonts/OFL.txt`).
