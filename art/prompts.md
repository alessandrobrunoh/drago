# Immagini generate

Al momento nessuna immagine è generata: tutta la grafica è disegnata dal codice
di `tools/atlas`. Per sostituire un soggetto basta salvare l'immagine in
`art/source` e rieseguire lo strumento, senza toccare il gioco.

## Come sostituire un soggetto

1.  Generare un'immagine PNG con sfondo trasparente, divisa in celle uguali. Ogni
    cella contiene un fotogramma.
2.  Salvarla come `art/source/<gruppo>_<numero>@<colonne>x<righe>.png`. Le celle
    si leggono da sinistra a destra e dall'alto in basso.
3.  Eseguire `cargo run --manifest-path tools/atlas/Cargo.toml`.

Lo strumento riduce l'immagine alla griglia di pixel, usa i colori di
`art/palette.png` e la adatta alla misura del soggetto che sostituisce.

| Gruppo | Numero | Fotogrammi |
|---|---|---|
| `bodies` | 0 giocatore, 1 goblin, 2 arciere, 3 sciamano | 60: 30 di fronte e 30 di spalle |
| `weapons` | 0 spada, 1 arco, 2 bastone, 3 lancia | 60, gli stessi del giocatore |
| `dragon` | 0 di fronte, 1 di spalle | 31 |
| `props` | da 0 a 14, nell'ordine di `Prop` in `src/world/grid.rs` | 4 varianti |
| `tiles` | 0-3 terreno delle zone, 4-7 sentieri, 8 arena | 4 varianti |
| `chest` | 0 | 2: chiusa, aperta |
| `spell_icons` | 0 | 22, nell'ordine di `SpellId` |
| `item_icons` | 0 | 10, nell'ordine di `ItemId` |

Ordine dei fotogrammi:

*   **Personaggi:** 4 fermo, 8 camminata, 6 attacco, 6 lancio, 6 morte.
*   **Drago:** 4 fermo, 4 camminata, 5 artiglio, 5 soffio, 5 coda, 8 morte.

Di fronte il soggetto guarda in basso a destra, di spalle in alto a destra. Le
altre due direzioni sono specchiate dal gioco.

## Richieste

Base comune, da mettere all'inizio di ogni richiesta:

> Pixel art per un gioco isometrico fantasy, vista dall'alto con rombi 2:1. Pixel
> netti e tutti della stessa dimensione, contorno scuro di un pixel, luce
> dall'alto a sinistra (dal davanti per i personaggi, che devono avere il viso
> illuminato), ombre fredde tendenti al viola. Usa solo i colori della
> palette allegata. Sfondo trasparente, nessuna ombra a terra, nessun testo.
> Soggetto originale, non preso da altri giochi.

Poi, per ogni soggetto:

*   **Giocatore:** avventuriero con capelli castani folti, sciarpa rossa e tunica
    verde acqua, mani vuote. Testa grande, circa tre teste di altezza.
*   **Goblin:** pelle verde, orecchie lunghe, bandana rossa, clava di legno.
*   **Arciere scheletro:** cappuccio blu, ossa chiare, occhi azzurri accesi, arco.
*   **Sciamano:** veste viola con orlo dorato, maschera d'osso, piume colorate,
    bastone con teschio.
*   **Drago:** quattro zampe e ali grandi, squame arancioni e rosse, ventre
    giallo, corna chiare, coda appuntita.
*   **Animazioni:** griglia di *N* fotogrammi dello stesso personaggio, stessa
    scala e stessa posizione dei piedi in ogni cella. Indicare l'azione di ogni
    riga.

Accanto a ogni immagine aggiunta va scritta qui la richiesta completa e il
modello usato, per poterla rigenerare con lo stesso stile.
