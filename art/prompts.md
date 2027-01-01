# Atlanti e guida al disegno

Dalla radice del progetto eseguire `cargo run --manifest-path tools/atlas/Cargo.toml`.
Il codice disegna i fotogrammi, salva la tavolozza in `art/palette.png`, compone
i sette fogli in `apps/client/assets/atlas` e scrive le coordinate in `crates/client/src/render/frames.rs`.
I fogli sono larghi 2048 px, quello delle armi 4096. Le dimensioni qui sotto sono quelle delle **celle
prima del ritaglio**: lo strumento elimina i margini vuoti e corregge il punto
di ancoraggio, tranne per le icone che restano intere.

## Stile

Fantasy vivace, personaggi originali con testa grande, mani e scarponi ben
leggibili. Occhi di 1×2 o 2×2 px. Disegnare alla risoluzione finale, con forme
compatte e un contorno scuro selettivo di un pixel. Luce dall'alto a sinistra,
ombre fredde tendenti al viola. Ogni riga della tavolozza contiene ombra,
colore di base e luce: al massimo tre toni per materiale oltre al contorno.
Niente sfumature, retini, rumore, punti isolati o bordi sfocati. Trasparenza
parziale solo per le ombre a terra e le parti soffuse degli effetti.
Il terreno deve restare più tranquillo e meno contrastato delle figure.

Per valutare una sequenza, ingrandirla almeno quattro volte senza interpolare,
su un prato e accanto a un albero. Verificare che i piedi restino sul terreno,
che i volumi siano costanti e che il movimento si legga anche in silhouette.
Alternare preparazione, scatto con scia allungata, slancio residuo e rientro.

Per guardare un'arma in mano o le icone senza riscrivere i fogli, aggiungere al
comando `-- preview prova.png weapon LogAxe 0,49-55` oppure
`-- preview prova.png icons`. Le righe sono le cinque direzioni.

## `characters.png`

Celle 112×112, piedi in (56, 68), figura alta circa 33 px senza accessori.
Cinque direzioni sullo schermo: basso, basso-destra, destra, alto-destra, alto.
Il gioco specchia le tre direzioni intermedie. Ogni striscia ha 375 fotogrammi;
l'indice è `direzione * 75 + fotogramma`, a partire da zero.

* `BODIES`: 0 avventuriero dai capelli castani spettinati, sciarpa rossa,
  tunica verde acqua, mani vuote; 1 goblin verde con lunghe orecchie, bandana
  rossa e clava; 2 arciere scheletro con cappuccio blu, occhi luminosi e arco;
  3 sciamano in veste viola con orlo d'oro, maschera d'osso, piume e bastone
  con teschio. Poi i parassiti del drago morto: 4 larva color avorio con testa
  bruna, tenaglie e braci nel ventre; 5 sanguisuga verde acqua, ritta sulla coda,
  con bocca rotonda piena di denti; 6 vescica viola su sei zampe, gonfia di bile
  ardente, che da 42 scoppia. Poi la corte delle maschere: da 7 a 12
  l'avventuriero con una maschera bianca, una lacrima d'oro e mani vuote; 13 il
  Senza Volto, alto 45 px, con tricorno e piuma rossa, volto liscio, giacca
  viola, mantello nero e una lama di specchio. Poi gli abitanti del faro: 14
  falenina, 15 guardiano cieco, 16 spegnitore.
* `CRAFTERS`: 6 fotogrammi di respiro lento, una sola direzione. 0 Bruna, fabbra
  con crocchia scura, fascia rossa, grembiule di cuoio e martello in spalla,
  guarda in basso a sinistra; 1 Oreste, vecchio con barba bianca, berretto e
  camicia blu, che porge un regalo, guarda in basso a destra; 2 Caronte,
  scheletro con cappuccio blu e tunica viola, che alza una lanterna azzurra,
  guarda in basso a sinistra.

| Intervallo | Movimento |
|---|---|
| 0–5 | Respiro, in ciclo |
| 6–13 | Corsa, appoggi a 6 e 10, busto inclinato, capelli e stoffa al vento |
| 14–20 | Fendente, impatto a 17 |
| 21–26 | Affondo, impatto a 24 |
| 27–32 | Tensione dell'arco, rilascio a 31 |
| 33–39 | Raccolta di energia, lancio a 37 |
| 40–41 | Contraccolpo |
| 42–48 | Caduta, ultimo fotogramma a terra |
| 49–55 | Colpo dall'alto a due mani, impatto a 53 |
| 56–61 | Due stoccate alternate, impatti a 58 e 60 |
| 62–67 | Balestra alla spalla, tiro a 65 con rinculo |
| 68–74 | Oggetto alzato e scosso, impatto a 72 |

Gli ultimi quattro movimenti sono solo del giocatore e di 12, il riflesso che ne
porta il volto: gli altri ripetono il fotogramma 0 della stessa direzione.

## `weapons.png`

`WEAPONS`: celle, base e strisce di `BODIES`. Stessa posa del giocatore, senza le
parti nascoste dal corpo.

* 0 spada, 1 arco, 2 bastone sacro, 3 lancia del drago color brace, 4 bastone di
  fuoco con fiamma fra due punte, 5 mazza a coste d'acciaio.
* 6–35 le armi di [arsenal.md](../docs/designs/arsenal.md), nell'ordine dei file
  in `tools/atlas/src/arsenal`. Al massimo 34 px dal pugno alla punta.
* Le 36 strisce si ripetono per tier: finiture in bronzo, acciaio, oro.
* 108 ascia, 109 mazzuolo, 110 piccone, una sola striscia per i tre tier.

## `dragon.png`

Vharok: quattro zampe, grandi ali, squame rosso-arancio, ventre giallo, corna
chiare e coda spinosa. Altezza indicativa 75 px, larghezza massima 190 px.
`DRAGON`: una striscia di 55 fotogrammi per ciascuna delle cinque direzioni
precedenti. Cella 224×176; (112, 112) è il punto a terra sotto il centro del
corpo. `DRAGON_MOUTH` dà lo scarto fino alle fauci durante il soffio, con
ascissa positiva verso destra e ordinata positiva **verso l'alto**.

| Intervallo | Movimento |
|---|---|
| 0–5 | Respiro, ali e coda in movimento |
| 6–13 | Passo pesante |
| 14–20 | Artigliata, impatto a 18 |
| 21–29 | Inspirazione con petto luminoso, fauci aperte da 26, ciclo 27–29 |
| 30–37 | Rotazione e colpo di coda, impatto a 34 |
| 38–44 | Ruggito, testa alta e ali spiegate da 41 |
| 45–54 | Crollo e immobilità |

## `environment.png`

Un rombo misura 48×24 px. Uno spostamento di `(x, y)` caselle corrisponde a
`((x-y)*24, (x+y)*12)` px, con asse verticale verso il basso.

* `TILES`: quattro varianti per prato, foresta, rocce, cenere, poi i quattro
  sentieri nello stesso ordine, l'arena, l'isola e il lastricato della città,
  a lastre chiare con fughe poco più scure. `EDGES`: stessi materiali,
  lati −X, +X, −Y, +Y. Ancoraggio in alto a sinistra per entrambi.
  Dalla striscia 11 di `TILES`, i due pavimenti di ogni dungeon.
* `DUNGEON_WALLS`: celle 48×84, base (24, 71), quattro varianti. Sedici pezzi di
  muro per dungeon, uno per ogni modo di unirsi a quelli accanto: sommare 1 in
  basso a destra, 2 in basso a sinistra, 4 in alto a sinistra, 8 in alto a destra.
* `DUNGEON_PROPS`: celle e base di `PROPS`, quattro varianti. Nove arredi per
  dungeon, da `1` a `9` nelle mappe. Gli ultimi due sono piatti, a terra.
* `PROPS`: celle 96×108, base (48, 93), quattro varianti per quercia, betulla,
  pino, albero secco, masso, cristallo, pilastro, ceppo, cespuglio, felce,
  fiori, erba, funghi, ciottoli, ossa. Chiome a gruppi di foglie ben distinti.
* `RAW`: celle e base di `PROPS`, quattro varianti. 0 quercia e 1 betulla di
  tier 2, scure; 2 masso di granito, 3 schegge di ossidiana con crepe di brace;
  4 masso con vena di rame, 5 di ferro, 6 di brace; 7 mucchio di pietre.
  Tier 1 chiaro, tier 2 scuro, tier 3 nero e brace.
* `GIANTS`: celle 176×240, base (88, 222), quattro varianti per quercia,
  betulla, pino, albero secco. Alti circa 215 px, tronco largo quanto una
  persona: non si tagliano e si devono riconoscere da lontano.
* `PALISADE`: celle 64×60, base (32, 48), quattro varianti di cinque pali
  appuntiti. Un pezzo per casella, uguale da ogni lato e largo quanto la casella,
  così l'anello si chiude anche in diagonale.
* `BUILDINGS`: celle 176×160, base (88, 116) al centro di 3×3 caselle. 0 bottega
  gratuita, tetto blu, tenda a righe e insegna con un regalo, fronte in basso a
  destra; 1 bottega con materiali, tetto rosso, forgia, tronchi e insegna con
  incudine, fronte in basso a sinistra; 2 casa con tetto di paglia.
* `CHEST`: 48×48, base (24, 35). Chiuso, tre fasi di apertura, aperto con luce dorata.
* `SHADOW_SMALL`, `SHADOW_MEDIUM`, `SHADOW_LARGE`, `SHADOW_DRAGON`: ombre
  centrate di 20×9, 33×15, 53×24 e 113×50 px.

## `effects.png`

L'ordine dei nove aspetti è acciaio, osso, luce sacra, fuoco, gelo, oscurità,
pietra, furia, foglia. Ancoraggio al centro salvo indicazioni diverse.

| Gruppo | Cella | Strisce × fotogrammi, ordine |
|---|---|---|
| `SPARKS` | 12×12 | 9×4, particelle sempre più piccole |
| `ARROWS` | 24×24 | 1×16, da destra in senso orario sullo schermo |
| `ORBS` | 16×16 | 2×4, luce e oscurità |
| `METEOR` | 48×64 | 1×4, caduta verticale, base (24, 64) |
| `STARS` | 24×12 | 1×4, stelle rotanti |
| `CLICK` | 24×12 | 1×5, bersaglio che si chiude e svanisce |
| `MOUNT_SIGN` | 33×28 | 1×3, fumetto con ferro di cavallo e mouse, uguale per tutte le cavalcature, punta in basso (16, 24): pronto, puntato con bordo dorato, grigio |
| `SWINGS` | 224×136 | 2×96, lama e tre artigli, piedi (112, 80) |
| `WHIRL` | 224×160 | 1×6, vortice di raggio 3 caselle, base (112, 100) |
| `IMPACTS` | 32×32 | 9×5, esplosioni d'impatto |
| `EXPLOSION` | 160×160 | 1×8, lampo, fuoco e fumo, raggio 2, base (80, 112) |
| `SHOCKWAVES` | 288×160 | 4×6, pietra, furia, gelo e luce, raggio massimo 4 |
| `FLAMES` | 24×24 | 1×8, fiammata e fumo |
| `DUST` | 16×16 | 1×5, polvere, base (8, 12) |
| `PILLAR` | 32×112 | 1×6, luce sacra discendente, base (16, 104) |
| `AURAS` | 40×24 | 5×6, luce, pietra, furia, gelo e oscurità |

In `SWINGS` l'indice è `direzione * 6 + fotogramma`: sedici direzioni a passi
di 22,5° sul terreno, partendo da +X, prima della proiezione. Scia a 9 px dal
suolo. Lama: arco di 90° e raggio 2,5 caselle. Artigli: 60° e raggio 3.

## `icons.png` e `runes.png`

Le icone sono dipinte, non disegnate a pixel: qui non valgono la tavolozza né le
regole di stile di sopra. Ogni icona è un file di 128×128 px in `art/icons`, con il
nome che ha nel gioco. Le scrive `npm run icons`, in `tools/models`.

| Cartella | Gruppo | Sfondo |
|---|---|---|
| `spells` | `SPELL_ICONS` | pieno |
| `statuses` | `STATUS_ICONS` | pieno |
| `signs` | `FOCUS_ICON`, `RESIST_ICON` | pieno |
| `signs` | `GOLD_ICON`, `FAME_ICON` | trasparente |
| `items` | `ITEM_ICONS` | trasparente |
| `runes` | `runes.png`: rune di 108 px, sigilli (`seal…`) di 288 px | trasparente |

* Un solo soggetto grande, con volume, luce dall'alto a sinistra e contorno scuro.
  Dietro, un fondo profondo con un bagliore del colore della magia. Diagonali forti.
* Niente cornice: la mette l'interfaccia.
* Una spell deve dire che cosa fa, e distinguersi dalle altre prima per la sagoma e
  poi per il colore. Uno stato è una cosa sola, perché si vede a 22 px.
* I tier di un oggetto si riconoscono dalla materia: rame e cuoio; acciaio con una
  gemma blu; metallo nero, oro e brace.
* Le rune hanno ciascuna la propria sagoma: rombo con fiamma, quadrato con monte,
  cerchio con sole, triangolo con occhio. Quelle rotte sono di pietra grigia.

Per cambiare un'icona si modifica la sua ricetta in `tools/models/icons`, oppure si
mette al suo posto un altro PNG quadrato con lo stesso nome: `tools/atlas` lo adatta
alla misura giusta. `npm run icons -- <nome>` lo riscriverebbe.

## `mounts.png`

`MOUNTS`: 0 cavallo sauro, 1 lupo del gelo, 2 cucciolo di Vharok.
Celle 176×144, punto a terra (88, 100).
Stesse direzioni dei personaggi, indice `direzione * 45 + fotogramma`.
Il cavaliere è l'avventuriero senza arma, disegnato insieme alla cavalcatura.

| Intervallo | Movimento |
|---|---|
| 0–5 | Respiro, solo animale con sella |
| 6–11 | Respiro con cavaliere |
| 12–19 | Galoppo, appoggi a 12 e 16 |
| 20–21 | Contraccolpo |
| 22–28 | Q: artigliata, impatto a 25 |
| 29–35 | W: battito d'ali, impatto a 32 |
| 36–44 | E: inspirazione, petto luminoso, fauci aperte da 41, ciclo 42–44 |

Solo il cucciolo usa le abilità; per cavallo e lupo ripetere il fotogramma 6
da 22 a 44. `CUB_MOUTH` indica le fauci durante il soffio rispetto al punto
a terra, come `DRAGON_MOUTH` (ordinata positiva verso l'alto).

## `dungeons.png`

I disegni sono in `tools/atlas/src/dungeons`, un modulo per dungeon, nell'ordine
di `DungeonId`: drago morto, faro, maschere.

* `PORTALS`: celle 128×128, base (64, 104), otto fotogrammi in ciclo. Per ogni
  dungeon il portale nel mondo aperto, poi quello per uscire.
* Il furto del Senza Volto, otto fotogrammi al centro della cella.
  `THIEF_MIRROR`: 48×56, specchio dorato in cui affiora una maschera.
  `THIEF_SHARDS`: 16×16, schegge che girano, di vetro, d'oro e una piccola
  maschera. `THIEF_BURST`: 96×96, lampo e vetro che va in pezzi.
* `BRAZIERS`: celle 64×96, base (32, 84), otto fotogrammi in ciclo. Solo coppa e
  fiamma dei bracieri del faro, spenti e accesi: il piedistallo è un arredo.
* Un gruppo per ogni boss grande quanto Vharok, con celle, direzioni e
  fotogrammi di `dragon.png`.
* `HEART`: il cuore della madre di Vharok, uguale da ogni lato. Muscolo rosso con
  crepe di brace, vasi recisi in alto e radici a terra. Da 21 a 25 si gonfia e si
  accende, a 26 dà il battito.
* `VEINS`: rombi 48×24, base (24, 12), quattro luci per quattro varianti. Vene del
  pavimento prima del battito: attraversano i lati del rombo sempre a metà.
* `CREST`: 6 fotogrammi 40×48 in ciclo, base (20, 42). Una fiamma dell'onda.

## Sostituire una striscia

È possibile inserire in `art/source` un PNG con celle uguali chiamato
`<gruppo>_<striscia>@<colonne>x<righe>.png` in minuscolo, ad esempio
`bodies_0@75x5.png`. Le celle si leggono per righe da sinistra a destra.
Lo strumento adatta scala e posizione all'insieme dei fotogrammi originali,
riconduce i colori alla tavolozza e rende la trasparenza binaria. Per ombre
ed effetti semitrasparenti conviene quindi intervenire direttamente nel codice.
Le icone e le rune non passano di qui: si sostituiscono in `art/icons`.
