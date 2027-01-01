# Combattimento: regole, statistiche e attacco automatico

*   **Author:** Alessandro Bruno
*   **Status:** Nel gioco. I valori sono ancora da misurare
*   **Date:** 2026-12-31

--------------------------------------------------------------------------------

## Overview

Questo documento dice **come funziona** un combattimento: che cos'è una spell, che
cosa sono buff e debuff, come si calcola un danno, come si comportano i nemici.

Quali armi, spell, rune, elmi, armature e scarpe ci sono, con tutti i numeri, è in
[arsenal.md](arsenal.md).

Ogni personaggio combatte con ciò che indossa. L'arma dà le spell Q, W ed E, l'elmo
la R, l'armatura la D, le scarpe la F. Il ruolo viene dalla **runa** montata
sull'arma: Fuoco fa danno, Pietra difende, Sacra cura, Arcana aiuta. Nemici e drago
seguono le stesse regole del giocatore.

## Goals

### Sistema delle spell

Una spell si descrive combinando poche caratteristiche indipendenti. Ogni
combinazione sensata deve funzionare senza scrivere codice apposta.

*   **Mira:** su un personaggio, in una direzione, su un punto a terra, oppure
    attorno a sé senza mirare.
*   **Chi colpisce:** il personaggio giusto sotto il mouse, altrimenti quello
    selezionato, altrimenti il più vicino al mouse, se stessi per le cure, il punto
    del mouse. Una spell a terra o in una direzione mira a dove si trova il
    selezionato, se è a tiro. Scatti e teletrasporti seguono sempre il mouse. La
    scelta è del client: il server riceve solo punto e bersaglio.
*   **Alt e il tasto:** la spell va subito su se stessi, se può.
*   **Arrivo:** colpo immediato su un'area, proiettile che vola e si può schivare,
    zona che resta a terra e agisce nel tempo.
*   **Tempo:** istantanea, con lancio (cast time), oppure canalizzata (channeling),
    cioè attiva finché il personaggio continua.
*   **Interruzione:** lancio e canalizzazione possono essere interrompibili o no.
*   **Movimento durante la spell:** fermo, rallentato o libero.
*   **Fermata dopo il lancio (stand time):** per esempio 0,1 secondi fermo anche
    per una spell istantanea.
*   **Tipo di danno:** fisico o magico, ciascuno con la propria difesa.
*   **Effetti:** danno, cura, scudo, mana, spostamento, buff e debuff.
*   **Runa:** la stessa spell cambia i suoi passi secondo la runa dell'arma.

I buff e i debuff possono cambiare danni fatti e subiti, cure fatte e ricevute,
difese, velocità di movimento, velocità di attacco e ricariche. I debuff si tolgono
agli alleati (purificazione) e i buff si tolgono ai nemici (dissoluzione).

Il controllo dei nemici segue questa tabella, uguale per giocatori e nemici:

| Controllo | Camminare | Lanciare spell | Attacco automatico | Spell di movimento |
|---|---|---|---|---|
| Stordimento (stun) | No | No | No | No |
| Radici (root) | No | Sì | Sì, se il bersaglio è a tiro | No |
| Silenzio (silence) | Sì | No | Sì | No |
| Rallentamento (slow) | Più piano | Sì | Sì | Sì |
| Spinta o trazione | No, finché dura | No, finché dura | No, finché dura | No, finché dura |

Una spell può dire di funzionare anche sotto un controllo, con `even_while`: la
Purificazione si usa anche da storditi.

### Statistiche

*   Ogni personaggio ha: vita, rigenerazione della vita, mana, rigenerazione del
    mana, danni, cure, difesa fisica, difesa magica, velocità di movimento,
    velocità di attacco.
*   Danni e cure sono due statistiche separate.
*   Tutti hanno 10 di difesa fisica e 10 di difesa magica di base, anche senza
    oggetti.
*   Nell'inventario un'icona **i** apre una finestra con ogni valore e da dove
    viene: base, oggetti, effetti attivi.
*   Lo stesso oggetto esiste in tre livelli di qualità (tier 1, 2 e 3). Un tier più
    alto dà valori più alti e ha un aspetto diverso. Le spell restano le stesse.

### Mana

*   Le spell consumano mana, che ha un massimo e torna da solo.
*   Senza mana si può sempre combattere con l'attacco automatico e con le Q gratuite.
*   Le Q di danno non costano quasi mai. Quelle che curano o danno scudi sì: gratis,
    un guaritore annullerebbe da solo e per sempre i danni di un avversario.

### Attacco automatico

*   **Spazio** porta il personaggio verso il nemico e lo attacca finché cade o
    arriva un altro ordine. Vale per il nemico selezionato, o per il più vicino al
    mouse se non ce n'è uno.
*   Anche il clic sinistro attacca. Nelle impostazioni si sceglie se basta un clic
    o ne servono due. Con due, il primo seleziona soltanto.
*   Danni, gittata e velocità dipendono dall'arma. L'attacco non consuma mana.

### Nemici e drago

*   Hanno le stesse statistiche del giocatore, mana compreso, e lo stesso attacco
    automatico.
*   Usano le spell con le stesse regole, senza codice riservato.
*   I tre nemici piccoli hanno un ruolo: goblin tank, arciere danni, sciamano
    guaritore.

### Limiti misurabili

*   Cinque persone attente, con chi protegge e chi cura, abbattono il drago in 2-4
    minuti con l'equipaggiamento di tier 2 o 3.
*   Senza chi cura il drago non cade, nemmeno in cinque con il tier 3.
*   Un duello senza cure dura 5-25 secondi a parità di tier. Chi cura resiste più a
    lungo, ma non per sempre.
*   In una battaglia nessuno resta senza poter agire per più di 4 secondi su 10.
*   Con 20 persone che combattono, il 99% dei passi del server dura meno di 8
    millisecondi. Un passo ne ha a disposizione 16,7.
*   `crates/rules/tests/balance.rs` prova i limiti sugli scontri con persone simulate.

I tempi misurati prima valevano per altre armi. Con quelle di oggi vanno misurati di
nuovo.

## Non-Goals

*   **Classi fisse.** Il ruolo dipende solo dalla runa e da ciò che si indossa.
*   **Livelli di esperienza e talenti.**
*   **Colpi critici, schivata casuale e resistenze a singoli elementi** come fuoco
    o gelo. Renderebbero più difficile capire e bilanciare i danni. I tipi di danno
    sono solo due: fisico e magico.
*   **Creazione degli oggetti.** È in [city.md](city.md). Scambio e perdita degli
    oggetti sono in [mercato.md](mercato.md) e [loot.md](loot.md).

## Critical User Journeys (CUJs)

### CUJ 1: Scegliere come usare un'arma

*   **Given**: Il giocatore è fuori dal combattimento con l'arco equipaggiato.
*   **When**: Apre la scheda, sceglie Freccia multipla e Frecce esplosive, poi esce
    e rientra nel gioco online.
*   **Then**: Q e W lanciano le spell scelte, e le scelte sono ancora lì al
    rientro.

### CUJ 2: Combinare due spell

*   **Given**: Il giocatore ha l'arco con Frecce esplosive e mana sufficiente.
*   **When**: Lancia Frecce esplosive e subito dopo Freccia multipla su un gruppo.
*   **Then**: La freccia scoppia attorno a ogni nemico colpito e consuma una sola
    delle dieci cariche. Finite le cariche, le frecce tornano normali.

### CUJ 3: Finire il mana

*   **Given**: Il giocatore combatte e non ha mana per la W.
*   **When**: Preme W, poi Spazio.
*   **Then**: La W non parte e un avviso spiega perché. Con Spazio il personaggio
    raggiunge il nemico e lo colpisce, mentre il mana torna.

### CUJ 4: Curare un gruppo

*   **Given**: Tre persone sono in gruppo. Una ha il Bastone da mago con la runa
    Sacra.
*   **When**: Un compagno viene ferito e il guaritore gli lancia la Sfera.
*   **Then**: Il compagno recupera vita. Chi non è del gruppo non riceve nulla.

### CUJ 5: Rispondere a uno stordimento

*   **Given**: Una persona con la runa della Pietra lancia Fendente dall'alto su due
    avversari. Uno ha uno Scudo arcano, l'altro no.
*   **When**: Il colpo arriva e lo scudo regge.
*   **Then**: Il primo non è stordito, il secondo sì. Un secondo stordimento sulla
    stessa persona dura la metà.

### CUJ 6: Capire le proprie statistiche

*   **Given**: Il giocatore ha nell'inventario due elmi uguali di tier diverso.
*   **When**: Clicca sull'icona **i** e indossa quello di tier più alto.
*   **Then**: La finestra mostra i nuovi valori e quanto viene dall'elmo. Le spell
    dell'elmo restano le stesse.

### CUJ 7: Affrontare un nemico con le stesse regole

*   **Given**: Uno sciamano combatte accanto a un goblin ferito.
*   **When**: Lo sciamano lo cura più volte e finisce il mana.
*   **Then**: Smette di curare e usa l'attacco automatico finché il mana torna.

### CUJ 8: Interrompere una canalizzazione

*   **Given**: Un avversario canalizza Fire Art, e il primo cerchio è già a terra.
*   **When**: Il giocatore lo silenzia con Taglio del silenzio.
*   **Then**: La canalizzazione finisce e non si aprono altri cerchi. Quello già
    aperto continua fino alla fine.

### CUJ 9: Capire che cosa si ha addosso

*   **Given**: Un avversario ha due livelli di Bruciatura runica, e il giocatore lo
    ha selezionato.
*   **When**: Il giocatore passa il mouse sull'icona sotto il badge dell'avversario.
*   **Then**: Legge nome, danni al secondo, livelli, tempo rimasto e che si può
    purificare. Quando l'effetto finisce, icona e riquadro spariscono.

## Technical Plan

### Idea di fondo

Ogni spell è una scheda di dati letta da un solo motore, che non sa se a lanciarla è
un giocatore, un nemico o il drago. Le spell sono file di poche righe con `#[spell]`.

Ogni caratteristica è un campo separato con un valore predefinito. Chi non la usa
non la scrive.

```mermaid
flowchart LR
    P["Giocatore: tasto o clic"] --> R["Richiesta di lancio"]
    N["Nemici e drago: scelta automatica"] --> R
    R --> C{"Mana, ricarica, silenzio, distanza"}
    C -- "no" --> X["Rifiutata, con il motivo"]
    C -- "sì" --> L["Lancio"]
    L -- "interrotto" --> I["Ricarica parte, mana salvo"]
    L -- "finito" --> S["La spell parte e consuma mana"]
    S --> A["Area immediata"]
    S --> J["Proiettile"]
    S --> H["Canalizzazione"]
    A --> E["Effetti"]
    J --> E
    H --> E
    E -- "apre un'altra spell" --> A
    E --> V["Scudo, difese, vita, buff, debuff, spostamenti"]
```

### Le fasi di una spell

1.  **Controllo.** Il server verifica ricarica, mana, distanza e stati di chi
    lancia. Un rifiuto dice il motivo, che il client mostra.
2.  **Lancio** (`cast_time`). Se viene interrotto la ricarica parte, ma il mana non
    viene consumato.
3.  **Partenza.** Il mana viene consumato e la ricarica comincia. Da qui area e
    proiettile vivono da soli.
4.  **Canalizzazione** (`channel`), se c'è. I passi della spell avvengono mentre il
    personaggio continua. Se smette, i passi rimasti spariscono.
5.  **Fermata** (`stand`), se c'è. Il personaggio non cammina per quel tempo.

Chi interrompe:

| Evento | Interrompibile | Non interrompibile |
|---|---|---|
| Stordimento, silenzio, spinta o trazione | Finisce | Continua. L'effetto resta sul personaggio |
| Radici, rallentamento, danno | Continua | Continua |
| Ordine di camminare, se la spell chiede di stare fermi | Finisce | Finisce |
| Tasto S, oppure morte | Finisce | Finisce |

Negli ultimi 0,25 secondi di lancio un ordine di camminare non annulla.

### Ricariche

*   Quelle dei giocatori sono legate al **tasto**. Chi cambia arma, o sceglie un'altra
    spell su quel tasto, aspetta i secondi che mancavano. Altrimenti due persone
    potrebbero passarsi un oggetto per usare due volte la stessa spell.
*   Quelle dei nemici, che non hanno tasti, sono legate alla spell.
*   Un effetto può farle correre di più, con il campo `cooldowns`. `-0.8` vuol dire
    ricariche più corte dell'80%, cioè cinque volte più veloci (Concentrazione).
    `-0.33` le accorcia di un terzo (Corsa). Vale solo finché l'effetto dura, su tutti
    i tasti. Due effetti si moltiplicano.

### Come si scrive una spell

| Campo | Valori | Se manca |
|---|---|---|
| `mana` | Numero | Errore: va sempre scritto, anche `0.0` |
| `school` | `Physical`, `Magic` | Errore se la spell fa danno |
| `delivery` | `Area`, `projectile(velocità, larghezza)`, `piercing(velocità, larghezza)`, `fan(quanti, gradi, velocità, larghezza)`, `wave(velocità)` | `Area` |
| `channel` | Secondi | Nessuna canalizzazione |
| `interruptible` | `true`, `false` | `true` |
| `walk` | `Still`, `Slowed(0.4)`, `Free` | `Still`, oppure `Free` se la spell è istantanea e non sposta |
| `stand` | Secondi fermo dopo la partenza | `0.0` |
| `motion` | `dash(caselle, secondi)`, `blink(caselle)` | Chi lancia non si sposta |
| `is_arrow` | `true`, `false` | `false`. Serve a Frecce esplosive |
| `area_duration` | Secondi in cui l'area si vede a terra | `0.0` |
| `anchored` | `true`: un'area attorno a chi lancia resta dove è stata aperta | `false`: lo segue |
| `even_while` | Controlli sotto cui si può usare lo stesso, per esempio `[Control::Stun]` | Nessuno |
| `max_targets` | Quante persone può prendere un passo | Tutte |
| `threat` | Minaccia in più a ogni nemico colpito | `0.0` |
| `note` | Una frase in più nella descrizione | Obbligatoria con `impl Action` |

Ci sono anche `escalation`, `recast`, `toggle`, `trigger`, `trail` e `held`, per
spell che crescono con i bersagli, si rilanciano, restano accese, scattano come una
trappola, lasciano una scia o si tengono premute.

Tre spell molto diverse tra loro:

```rust
// Canalizzata, interrompibile, si cammina più piano.
#[spell(
    key = "fire_tongue", name = "Lingua di fuoco",
    school = Magic, mana = 30.0, cooldown = 12.0, cast_time = INSTANT,
    channel = 2.5, walk = Slowed(0.4),
    targeting = Direction, look = Fire,
    steps = repeat::<10>(0.25, cone(5.0, 50.0), &[damage(30.0), inflict(Burning)]),
)]
pub struct FireTongue {}

// Resta dove è stata aperta, e ogni mezzo secondo rinnova l'effetto a chi è dentro.
#[spell(
    key = "bubble", name = "Bolla protettiva",
    mana = 25.0, cooldown = 35.0, cast_time = INSTANT,
    targeting = Caster, look = Light,
    anchored = true, area_duration = 6.0,
    steps = repeat::<12>(0.5, circle(5.0), &[grant(Sheltered)]),
)]
pub struct Bubble {}

// Scatto. Il primo effetto dura quanto lo scatto, il secondo arriva alla fine.
#[spell(
    key = "roll", name = "Capriola",
    mana = 10.0, cooldown = 20.0, cast_time = INSTANT,
    targeting = Direction, look = Slash,
    motion = dash(4.5, 0.5),
    steps = [
        hit(Shape::Unit, &[grant(Rolling)]),
        hit(Shape::Unit, &[grant(Swift)]).after(0.5),
    ],
)]
pub struct Roll {}
```

**Le rune.** Una spell d'arma scrive nell'attributo i passi senza runa, e sotto quelli
con Fuoco, Pietra, Sacra e Arcana, sempre in quest'ordine. In fondo si può cambiare
altro, runa per runa:

```rust
runic_variants!(
    RunicSkyArrow,
    &[hit(circle(3.0), &[damage(430.0), inflict(Stunned.lasting(1.0))]).after(0.2)],
    &[hit(circle(3.0), &[damage(150.0), inflict(Stunned.lasting(2.0))]).after(0.2)],
    &[hit(circle(3.0), &[damage(100.0), heal(330.0), cleanse_one()]).after(0.2)],
    &[hit(circle(3.0), &[damage(120.0), grant(ArcaneWard.shielding(200.0))]).after(0.2)],
    stone { threat: 400.0 }
);
```

**Gli effetti.** `damage`, `heal`, `inflict` per un debuff, `grant` per un buff,
`to_caster(buff)` per chi lancia, `shield_per_target(quanto, secondi)`, `cleanse()` e
`cleanse_one()` per togliere tutti i debuff o uno solo, `purge()` per togliere i buff ai
nemici, `push`, `pull` e `repel` per spostare, `deny_passage()` per un muro che non si
passa, `restore_mana(n)`, `raise(spell)` e `raise_for_ally(spell)` per lanciare un'altra
spell dove si trova il bersaglio.

La descrizione che il giocatore legge nasce dai dati. Dice anche tipo di danno,
mana, canalizzazione, se è interrompibile e come ci si muove.

### Buff e debuff

Ogni effetto si definisce una volta sola, con i suoi valori standard. Le spell lo
richiamano per nome e, se serve, ne cambiano i valori. Gli attributi sono `#[buff]` e
`#[debuff]`; dietro c'è una sola struttura, `StatusDef`.

Tutti i campi seguenti sono facoltativi:

| Campo | Che cosa dice | Se manca |
|---|---|---|
| `on_apply` | Che cosa succede subito, per esempio `[damage(10.0)]` | Niente |
| `tick`, `every` | Che cosa succede nel tempo, e ogni quanti secondi | Niente, `1.0` |
| `school` | Tipo del danno che l'effetto fa | Errore se fa danno |
| `max_stacks` | Quante volte si può accumulare | `1` |
| `immunity` | Secondi di immunità a questo effetto quando finisce | `0.0` |
| `cleansable` | Se si può togliere. Un debuff lo tolgono le spell con `cleanse()`, un buff quelle con `purge()` | `true` |
| `persist_death` | Se resta dopo la morte e una battaglia, e si salva uscendo dal gioco. Solo per un buff con `cleansable = false` | `false` |
| `persist_logout` | Se si salva uscendo dal gioco ma si perde morendo. Solo per un buff con `cleansable = false` | `false` |
| `meal` | È un cibo: se ne ha uno alla volta | `false` |
| `max_health`, `mana_regen` | Cambi in percentuale della vita massima e del mana che torna | `0.0` |
| `fame` | Fama in più da ogni nemico | `0.0` |
| `stun`, `root`, `silence` | Controllo | `false` |
| `dealt`, `taken`, `speed`, `heal_dealt`, `heal_taken`, `physical_defence`, `magic_defence`, `attack_speed` | Cambi in percentuale | `0.0` |
| `cooldowns` | Quanto accorcia le ricariche: `-0.8` è l'80% in meno | `0.0` |
| `shield` | Quanto danno assorbe | `0.0` |
| `health_shield` | Uno scudo come parte della vita massima di chi lo porta: `0.5` è la metà | `0.0` |
| `evasive` | Niente di ciò che fanno i nemici lo raggiunge. Gli alleati sì | `false` |
| `arrow_burst` | Le frecce scoppiano. `shots` dice quante | Nessuno |
| `lifesteal`, `reflect`, `immune_to` | Effetti speciali | Nessuno |

```rust
// Subito 5 danni, poi 6 al secondo. Si accumula fino a 3 volte.
#[debuff(
    key = "burning", name = "Bruciatura", duration = 4.0, school = Magic,
    on_apply = [damage(5.0)],
    tick = [damage(6.0)],
    max_stacks = 3,
    cleansable = true,
)]
pub struct Burning {}

// Dura poco più di un battito della Bolla: chi esce la perde subito.
#[buff(
    key = "sheltered", name = "Nella bolla", duration = 0.7,
    physical_defence = 0.6, magic_defence = 0.6, heal_taken = 0.3,
)]
pub struct Sheltered {}
```

Nelle spell:

```rust
inflict(Burning)                              // valori standard
inflict(Burning.dealing(20.0))                // 20 danni al secondo
inflict(Burning.dealing(20.0).lasting(6.0))   // e dura 6 secondi
grant(ArcaneWard.shielding(200.0))            // scudo da 200
```

Nome, icona, tipo e accumulo non si cambiano da una spell: chi vede l'icona deve
sapere di che effetto si tratta. Se serve altro, si crea un nuovo effetto.

Regole di accumulo:

*   Ogni applicazione aggiunge un livello e rinnova la durata di tutti. Al massimo
    dei livelli il più debole lascia il posto, se quello nuovo è più forte.
*   Il massimo vale **per bersaglio**, non per autore. Dieci maghi sullo stesso
    nemico arrivano a 3 bruciature in tutto.
*   Uno stesso lancio aggiunge al massimo un livello per bersaglio. Altrimenti una
    spell che colpisce dieci volte arriverebbe da sola al massimo in un attimo.
*   Ogni livello ricorda autore e valori di quando è nato. Serve ad assegnare
    l'uccisione.
*   `on_apply` agisce a ogni livello aggiunto, non ai semplici rinnovi.
*   I cambi in percentuale si moltiplicano per il numero di livelli, entro i limiti
    generali.
*   La purificazione toglie tutti i livelli degli effetti con `cleansable = true` e
    lascia gli altri. La descrizione dell'effetto dice quando non si può togliere.
*   L'immunità parte comunque finisca l'effetto, anche se viene purificato.
*   Gli scudi si consumano a partire da quello che scade prima.

Stordimento, radici e silenzio non possono avere `immunity` né più livelli. Per loro
vale già la resistenza al controllo, e due regole insieme darebbero risultati
imprevedibili. Il compilatore lo impedisce.

### Statistiche e calcolo dei danni

Una sola struttura `Stats` contiene i dieci valori del personaggio. La usano le
schede di `#[item]`, `#[enemy]` e `#[player]`, con gli stessi nomi di campo.

```
statistica finale = (base del personaggio + oggetti indossati) x (1 + somma dei buff)

colpo = valore della spell x statistica danni
        x (1 + cambi al danno fatto)
        x Focus Fire x Escalation ad area (solo tra giocatori)
      -> prima lo scudo, che assorbe il colpo intero
danno = ciò che resta
        x (1 + cambi al danno subito)
        x riduzione della difesa fisica o magica
      -> poi la vita

cura  = valore della spell x statistica cure
        x (1 + cambi alle cure fatte) x (1 + cambi alle cure ricevute)
```

*   **Lo scudo viene prima delle difese.** Uno scudo da 200 assorbe 200 punti del
    colpo com'è partito, non 200 punti di danno già ridotto. Contro chi ha molta
    difesa uno scudo vale quindi meno di altrettanta vita.
*   Uno scudo cresce con la statistica delle cure di chi lo dà. Quello che è una parte
    della vita massima (`health_shield`) no: conta solo la vita di chi lo porta.
*   La riduzione della difesa è 100 / (100 + difesa). Con 10 di difesa si subisce il
    91% dei danni, con 28 il 78%, con 46 il 68%, con 100 il 50%. Vale anche per i
    danni nel tempo.
*   La difesa non scende sotto zero.
*   La finestra **i** e la scheda dell'oggetto mostrano la difesa insieme alla
    percentuale di danni evitati.
*   La somma dei cambi va da -75% a +200%, cure comprese. La velocità non scende
    sotto il 20%.
*   Mana e vita tornano una volta al secondo. La vita torna solo dopo 10 secondi
    senza colpi, il 3% al secondo. Il mana torna sempre, 3,5 volte più in fretta
    fuori dal combattimento.
*   La finestra **i** usa lo stesso calcolo delle regole, che restituisce ogni voce
    separata. Quello che si legge è quindi quello che viene applicato.

### Proiettili, zone e spostamenti

**Proiettili.** Il server li muove a ogni passo e controlla chi tocca il tratto
percorso, così un proiettile veloce non salta nessuno. Si fermano sul primo
bersaglio, oppure lo attraversano se sono `piercing`. Con `fan` partono insieme a
ventaglio, e ogni bersaglio può essere colpito da uno solo. Non toccano mai chi li ha
lanciati. I client ricevono soltanto partenza, direzione e fine: la posizione si
calcola dal tempo.

**Zone.** Sono spell con passi ripetuti nello stesso punto. Non serve un secondo
sistema. Un buff legato alla zona dura poco più di un passo, quindi sparisce quando
si esce. I passi che non toccano nessuno non mandano messaggi ai client.

**Cerchi aperti da un'altra spell.** Un effetto può lanciare un'altra spell dove si
trova il bersaglio, con `raise(spell)` se è un nemico e `raise_for_ally(spell)` se è un
alleato. Fire Art lo fa ogni secondo.

*   La spell aperta ha la stessa runa e lo stesso autore di quella che la apre.
*   Vive da sola: se chi lancia viene interrotto, i cerchi già a terra continuano.
*   Più cerchi nello stesso punto si sommano, perché sono lanci diversi.
*   La spell aperta non sta su nessun oggetto: non costa mana e non ha un tasto.

**Spostamenti.** Scatti, spinte e trazioni usano un unico componente `Shove`, con
direzione, velocità e tempo rimasto. Si fermano contro gli ostacoli. Chi è spinto
non cammina e non lancia. Un personaggio con radici può essere spinto.

**La Capriola.** Durante lo scatto chi rotola è `evasive`: aree, proiettili, onde e
attacchi automatici dei nemici non lo raggiungono, e quindi nemmeno i loro controlli.
Le cure e i buff dei compagni sì. Dura quanto lo scatto, mezzo secondo: va usata sul
colpo, non prima. I danni nel tempo già addosso continuano.

**Muri.** Un muro è una zona larga di traverso. Quello del Bastone da mago tocca
ognuno una volta sola. Con la runa della Pietra non fa danni, ma i nemici che
camminano non passano; chi lo lancia e il suo gruppo, o la sua squadra in battaglia,
lo attraversano.

**Frecce esplosive.** Lo scoppio nasce su ogni nemico colpito da una freccia e prende
chi gli sta vicino.

*   L'effetto conta le **frecce**, non i secondi: dopo dieci frecce andate a segno
    finisce, e comunque dopo 15 secondi.
*   Una freccia che ne colpisce tanti scoppia su ognuno e conta una volta sola.
*   Una freccia che non colpisce nessuno non conta.
*   Contano l'attacco automatico dell'arco e ogni spell con `is_arrow`.
*   La runa decide che cosa fa lo scoppio: danno, rallentamento, cura o marchio.

### Armi e oggetti

```rust
#[item(
    key = "runic_sabre", name = "Spada", weight = 4.0, tier = 1, slot = Weapon,
    category = RunicSabres,
    attack = melee(Physical, 40.0, 1.0).reaching(3.0),   // danno, secondi tra due colpi
    spells = [[RunicStrike, RunicSpin], [RunicOverhead, RunicDance], [RunicHush]],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct RunicSabre {}
```

**Tier.** Spada 1, 2 e 3 sono tre oggetti distinti, ognuno con la propria scheda. Il
campo `like` copia da un'altra scheda tutto ciò che non si riscrive, quindi le spell
restano scritte una volta sola:

```rust
#[item(
    key = "runic_sabre_2", tier = 2, like = RunicSabre,
    attack = melee(Physical, 48.0, 1.0).reaching(3.0),
    damage = 0.08, healing = 0.08,
)]
pub struct RunicSabre2 {}
```

*   Il menu degli artigiani usa `like` per riunire i tre tier sotto una voce sola.
    Deve indicare sempre il tier 1, mai una scheda che a sua volta copia da un'altra.
    Lo controlla il compilatore.
*   `tier` è facoltativo, perché alcuni materiali non ne hanno uno. Per armi e
    vestiti è obbligatorio.
*   Un test controlla che i tre tier di un oggetto abbiano lo stesso posto e le
    stesse spell, e che nessun valore scenda salendo di tier.
*   Un'arma ha un gruppo di spell per Q, uno per W e uno per E. Un vestito ha un
    gruppo solo. Il compilatore rifiuta gruppi vuoti o in numero sbagliato.

**Oggetti unici.** Ogni oggetto posseduto è un esemplare a sé, con un numero che lo
segue da un proprietario all'altro (`serial`, chiave della tabella `items`).

*   Le spell scelte appartengono all'oggetto, non a chi lo indossa. Chi lo toglie e
    lo rimette le ritrova. Chi lo riceve da un'altra persona trova quelle scelte dal
    proprietario precedente, e può cambiarle. Anche la runa è dell'oggetto.
*   Il database salva il nome della spell scelta, uno per gruppo. Così riordinare o
    aggiungere spell non tocca le scelte fatte. Se una spell non è più tra quelle
    dell'oggetto, vale la prima del gruppo.
*   Un oggetto creato mostra nella scheda **Creato da** e il nome di chi l'ha fatto,
    che non cambia più.

### Errori scoperti prima di avviare il gioco

`#[spell]`, `#[item]`, `#[buff]` e `#[debuff]` rifiutano di compilare quando:

*   una spell o un effetto nel tempo fa danno senza `school`;
*   manca `mana`;
*   un passo avviene dopo la fine della canalizzazione;
*   `interruptible = false` è scritto su una spell senza lancio né canalizzazione;
*   un proiettile non ha `range`, o la mira non è una direzione;
*   `first_touched` è usato senza `motion`;
*   `anchored` è scritto su una spell che non è attorno a chi la lancia;
*   una spell ha `threat` ma non colpisce i nemici;
*   una spell ha un `impl Action` ma non una `note`;
*   uno stordimento dura più di 2 secondi, anche quando una spell ne cambia la
    durata;
*   un effetto di controllo ha `immunity` o `max_stacks`;
*   un'arma non ha `attack`, o un vestito ce l'ha.

### Il ciclo dell'attacco automatico

*   È un componente del personaggio con bersaglio e tempo al prossimo colpo. Danno,
    tipo, gittata e ritmo vengono dall'arma, o dalla scheda per i nemici.
*   L'ordine `Attack` insegue il nemico e lo colpisce quando è a tiro.
*   Il colpo parte solo da fermi. Durante lancio e canalizzazione è sospeso, poi
    riprende da solo.
*   I buff possono cambiarne ritmo e danno. Con l'arco i colpi contano come frecce,
    quindi con Frecce esplosive scoppiano.
*   Il client manda soltanto il bersaglio. Spazio, clic singolo e doppio clic
    producono lo stesso ordine. Il doppio clic vale entro 0,3 secondi.

### Come scelgono i nemici

*   `#[enemy]` accetta le stesse statistiche, più `attack` e `mana`.
*   La scelta della spell controlla anche il mana. Se nessuna è adatta, il nemico
    usa l'attacco automatico.
*   Il drago è immune a stordimento, radici, silenzio, provocazione, spinte e
    trazioni. Subisce rallentamenti, danni nel tempo e debuff ai valori. L'immunità è
    un campo di `#[enemy]`, `immune_to = [Stun, Root, Silence, Taunt, Shove]`, quindi
    vale per qualsiasi boss.
*   Contro il drago la runa della Pietra serve a indebolirlo, a proteggersi e a
    tenerlo su di sé con la minaccia.
*   Il drago ha tanto mana da non restare mai senza durante uno scontro normale.
    La sua durata si regola con vita e difese.

### Minaccia

Ogni nemico piccolo e il drago tengono una lista dei giocatori con cui combattono e
attaccano chi ha più minaccia. Le regole sono in
[threat.rs](../../crates/rules/src/actors/threat.rs).

| Cosa | Minaccia |
|---|---|
| Danno | 1 per punto vita tolto davvero: niente scudi, niente danno oltre la morte |
| Cura | 0,5 per punto vita ridato davvero, a ogni nemico che ha già in lista chi cura o chi è curato |
| Bonus fisso, a ogni nemico colpito | Le spell con la runa della Pietra, secondo la tabella qui sotto |

| Spell con la Pietra | Bonus |
|---|---:|
| Colpo netto, Fendente dall'alto, Taglio del silenzio, Freccia dal cielo, Freccia demoniaca, Sfera, Meteorite | 400 |
| Giro di lama, Freccia multipla, Freccia perforante | 200 |
| Danza della lama, Fire Art | 150 a passo |
| Cerchio | 100 a battito |

*   La minaccia viene quindi dalla **runa**, non dai vestiti: nessun oggetto la
    aumenta, e nessuna spell dei giocatori obbliga un nemico ad attaccare qualcuno.
*   Il bersaglio cambia solo se qualcuno lo supera del 20%.
*   Il bonus è il campo `threat` di `#[spell]`: si aggiunge a ogni passo che colpisce,
    anche se uno scudo assorbe tutto.
*   I danni nel tempo e quelli restituiti contano per chi li causa, senza bonus.
*   Un nemico piccolo salta chi è a più di 15 caselle dalla sua casa, il drago chi è
    fuori dall'arena. Chi torna ritrova la propria minaccia.
*   Se nessuno in lista si può attaccare, vale il più vicino. Così comincia anche
    ogni scontro.
*   Chi muore, si scollega o è protetto in città esce dalla lista. La lista si svuota
    quando il nemico rinuncia e torna a casa, e quando lo scontro del drago
    ricomincia.
*   Chi sale su un animale viene dimenticato dai nemici piccoli che lo avevano in
    mente: se non hanno altri in lista tornano a casa. Non lo notano di nuovo finché
    non esce dalla loro vista, scende o li colpisce. Drago e boss non cambiano.
*   Un giocatore esce subito dal combattimento quando nessun nemico vivo lo ha come
    bersaglio o in lista. Valgono le eccezioni scritte in [drago.md](drago.md): gli
    altri giocatori, i nemici che scelgono a modo loro e i 2 secondi dall'ultimo
    colpo scambiato con un avversario vivo.
*   Nei dungeon vale lo stesso per i nemici piccoli, con due eccezioni: chi protegge
    un compagno va da chi gli è più vicino; chi vive nel buio del Faro attacca solo
    chi ha notato. I boss dei dungeon scelgono a modo loro.
*   La lista resta sul server. I client ricevono solo chi è il bersaglio (`Prey`) e
    mettono un "!" rosso sopra i nemici che attaccano il proprio giocatore.

### Gioco online e salvataggi

*   Il server decide tutto. Il client disegna e fa scorrere gli orologi.
*   Mana e statistiche complete arrivano solo al proprietario. La vita, i buff, lo
    scudo e il mana del bersaglio selezionato sono visibili a chi è vicino.
*   Client e server con schede diverse si rifiutano a vicenda: vanno pubblicati nello
    stesso momento.
*   Il database salva i nomi delle spell scelte per ogni oggetto. Non salva
    statistiche: si ricalcolano dagli oggetti.
*   Prima di una migrazione si copia il database. Un server vecchio non legge i dati
    nuovi, quindi per tornare indietro serve quella copia.

### Interfaccia

*   Barra del lancio e barra della canalizzazione hanno colori diversi. Quella non
    interrompibile ha un bordo grigio.
*   Sotto silenzio o stordimento i tasti delle spell si spengono e mostrano
    l'icona del motivo. Con le radici si spengono solo le spell di movimento.
*   La scheda dell'oggetto mostra i gruppi Q, W ed E con le spell tra cui scegliere.
*   Lo scudo è una parte bianca sulla barra della vita.
*   I numeri del danno fisico e magico hanno colori diversi.
*   Un clic sul proprio profilo, in alto a sinistra, apre al centro la scheda del
    personaggio, con Fama, Gold e tutte le statistiche. Con l'inventario aperto si sposta
    a sinistra, per confrontare l'equipaggiamento.
*   La Fama e i Gold guadagnati compaiono con la loro icona sopra la testa, scritti per
    intero, salgono e svaniscono. Li vede solo chi li guadagna.

**Icone di buff e debuff.** Ogni effetto ha la propria icona, disegnata come quelle
delle spell. Se manca, il gioco non compila.

*   Stanno in una fila sotto il badge in alto a sinistra: sotto il proprio, e sotto
    quello del personaggio selezionato, amico o nemico. Sotto la barra del drago
    c'è la stessa fila.
*   Prima i debuff, con bordo rosso, poi i buff, con bordo verde. Un effetto che non
    si può togliere ha il bordo grigio.
*   Un'ombra sull'icona scende con il tempo rimasto, come per le ricariche. Un numero
    nell'angolo mostra i livelli, se sono più di uno.
*   Con il mouse sopra si apre un riquadro con nome, che cosa fa, livelli, secondi
    rimasti e se si può togliere. I numeri sono quelli veri di quell'effetto, anche
    quando una spell ha cambiato i valori standard.
*   Focus Fire e la resistenza al controllo compaiono nella stessa fila, con lo
    stesso riquadro.
*   Oltre 8 icone la fila va a capo. Il riquadro non esce mai dallo schermo.

### Equilibrio tra gruppi

Quattro regole evitano che vinca sempre chi è in più.

**Resistenza al controllo.** Ogni tipo di controllo conta per conto suo:
stordimento, radici, silenzio, spostamento.

*   Il primo dura per intero, il secondo metà, il terzo un quarto. Poi c'è
    immunità a quel tipo.
*   Il conto si azzera dopo 15 secondi senza subire quel tipo.
*   Uno stesso lancio conta una volta sola.
*   Uno stordimento non può durare più di 2 secondi e uno spostamento più di 0,3.
    In questo modo stordimenti e spostamenti insieme restano sotto i 4 secondi.
*   Limite accettato: tipi diversi si possono ancora concatenare. Radici e silenzio
    insieme lasciano solo l'attacco automatico.

**Rallentamenti.** Restano fuori dal conto, perché non impediscono di agire. Quelli
delle spell d'arma però tengono una persona al massimo 6 secondi su 10.

**Focus Fire.** Più persone colpiscono lo stesso giocatore, meno danni riceve.

*   Contano gli avversari diversi che lo hanno colpito negli ultimi 5 secondi. I
    danni nel tempo non contano.
*   Dal terzo avversario in poi i danni ricevuti scendono del 5% ciascuno, fino a
    un massimo del 30%.

**Escalation ad area.** Un colpo che prende almeno 3 giocatori fa il 5% di danni in
più per ogni giocatore dal terzo in poi, fino a un massimo del 25%.

*   **Non vale per le spell delle armi.** Quelle crescono solo se lo dicono: oggi lo fa
    la sola Freccia demoniaca, con i suoi moltiplicatori.
*   Le spell delle armi non hanno un numero massimo di bersagli.

Focus Fire ed Escalation valgono solo tra giocatori, e contano solo giocatori.
Altrimenti il drago diventerebbe più resistente quando lo affronta un gruppo, e
colpire due goblin accanto a un avversario farebbe più male all'avversario. Un'icona
con il numero di avversari mostra Focus Fire.

## I nemici

| | Vita | Danni | Difesa fisica / magica | Velocità | Mana / rigenerazione | Attacco automatico | Spell |
|---|---|---|---|---|---|---|---|
| Goblin | 400 | 0,5 | 30 / 10 | 3,2 | 60 / 2 | 25 ogni 1,2 s, a 2 | Colpo stordente, Colpo pesante, Fendente |
| Arciere scheletro | 300 | 0,5 | 10 / 10 | 3,0 | 80 / 2 | 22 ogni 1,2 s, a 8 | Mano veloce, Tripla freccia, Freccia |
| Sciamano | 380 | 0,5 | 10 / 25 | 2,8 | 100 / 3 | 20 ogni 1,3 s, a 6 | Cura, Scudo sacro, Maledizione |
| Drago | 110000 | 1,8 | 30 / 30 | 2,5 | 1000 / 20 | 60 ogni 1,5 s, a 3 | Ruggito, Soffio di fuoco, Colpo di coda, Artiglio. Sotto metà vita anche Pioggia di meteore |

**Spell di nemici e drago.** Sono solo loro: nessun oggetto le dà. I danni vanno
moltiplicati per la colonna "Danni".

| Spell e `key` | Ricarica | Effetto |
|---|---|---|
| Fendente `slash` | 2,5 | 85 fisici, cono 2,5 di 90° |
| Colpo pesante `heavy_blow` | 2,5 | 60 fisici, Indebolito |
| Colpo stordente `stunning_blow` | 10 | 140 fisici, stun 1,5 s |
| Freccia `arrow` | 2,5 | 70 fisici |
| Tripla freccia `triple_arrow` | 2,5 | 3 proiettili a ventaglio, 80 fisici, rallenta |
| Mano veloce `quick_hand` | 18 | Attacchi automatici più rapidi |
| Cura `heal` | 10 | Cura 150 |
| Scudo sacro `holy_shield` | 10 | Scudo da 130 per 6 s |
| Maledizione `curse` | 6 | 100 magici, danni subiti +20% per 5 s |
| Artiglio `claw` | 1,6 | 75 fisici, cono 3 di 60° |
| Soffio di fuoco `fire_breath` | 25 | 4 colpi da 110 magici ogni 0,4 s, Bruciatura, cono 8 di 60° |
| Colpo di coda `tail_sweep` | 12 | 260 fisici, stun 1 s, cerchio 4, dopo 0,8 s |
| Pioggia di meteore `meteor_rain` | 18 | 5 cerchi di raggio 2, 170 magici l'uno |
| Ruggito `roar` | 10 | 200 magici, danni subiti +25% per 6 s, cerchio 12 |

*   Le cure dello sciamano sono moltiplicate per 0,4. Per il giocatore partono da
    1,0.
*   Il drago chiede un gruppo con chi cura: il suo Ruggito ferisce tutti ogni 10
    secondi circa e non si può evitare. Il resto si schiva.
*   Le maschere e gli altri nemici dei dungeon sono in [dungeon.md](dungeon.md).

## Alternatives Considered

I motivi riportati per le opzioni scartate sono gli svantaggi mostrati al momento
della scelta.

### Limite al controllo (scelta: A)

| Opzione | Come funziona | Quando non funziona |
|---|---|---|
| **A. Effetti sempre più corti** | Ogni tipo conta per conto suo: intero, metà, un quarto, poi immunità | Tipi diversi si possono concatenare |
| **B. Immunità unica** | Finito un controllo, si è immuni a tutti per 3 secondi | Un controllo debole fa sprecare quello forte di un compagno |
| **C. Riserva di tempo** | Al massimo 4 secondi di controllo ogni 10 | Serve una barra in più. Un controllo può essere tagliato a metà senza che si capisca perché |

*   **B, rejected by author:** toglierebbe valore a chi controlla proprio in gruppo.
*   **C, rejected by author:** aggiunge una barra e interruzioni difficili da
    spiegare. Contro gli attacchi di gruppo l'autore ha preferito aggiungere Focus
    Fire ed Escalation ad area.

### Dove si scrive il comportamento di una spell (scelta: C)

L'autore ha scelto la C: dati per tutte le spell, `impl Action` solo per la parte
che i dati non sanno esprimere. In quel caso `note` è obbligatoria, perché il gioco
non può spiegare del codice.

| Opzione | Vantaggi | Quando non funziona |
|---|---|---|
| **A. Solo dati, con condizioni** | Descrizione, area mostrata a terra e scelta dei nemici nascono dagli stessi dati, quindi non possono sbagliare. Gli errori si vedono in compilazione | Un effetto mai previsto richiede prima di estendere il motore |
| **B. Codice per ogni spell** | Libertà totale, `if` ed `else` normali | Il programma non può leggere il codice per sapere che cosa fa. Descrizione, area a terra, durata e istruzioni per i nemici vanno scritte a mano e possono non corrispondere |
| **C. Dati, e codice solo dove serve** | Le spell comuni restano sicure come in A, quelle speciali hanno `if` ed `else` | Una spell può stare in due punti. La nota scritta a mano può invecchiare, e i nemici non conoscono la parte in codice |

Il codice gira solo sul server e usa funzioni limitate (`damage`, `inflict`, `push`).
Formule, difese e mana restano quindi uguali per tutti.

*   **A, rejected by author:** un effetto non previsto obbligherebbe a cambiare il
    motore.
*   **B, rejected by author:** descrizioni, aree e istruzioni per i nemici andrebbero
    scritte a mano per ogni spell.

### Drago e controllo (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Immune** | Subisce solo rallentamenti e debuff ai valori | Lo scontro resta prevedibile e regolabile | Gli stordimenti contro il drago non servono |
| **B. Durata ridotta** | Subisce tutto tranne spinte e trazioni, per un quarto del tempo | Chi difende può interrompere un suo colpo | Con molti giocatori le interruzioni si sommano comunque |
| **C. Barra di resistenza** | Ogni controllo riempie una barra. Quando è piena, il drago cade per 3 secondi, poi la barra diventa più lunga | Tutto il gruppo collabora per un momento forte | È una meccanica solo del drago, da disegnare e spiegare |

*   **B, rejected by author:** in un gruppo numeroso il drago verrebbe interrotto di
    continuo.
*   **C, rejected by author:** è una meccanica in più usata da un solo nemico.

### Formula della difesa (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Rendimento calante** | Danno x 100 / (100 + difesa) | Ogni punto vale quanto il precedente in resistenza totale. Nessuno diventa immune | Il numero da solo non dice quanto protegge: va mostrata la percentuale |
| **B. Percentuale diretta** | Ogni pezzo toglie una percentuale, con un massimo del 60% | Si legge subito | Gli ultimi punti valgono molto più dei primi. Oltre il massimo un oggetto non dà niente |
| **C. Sottrazione** | Ogni colpo perde una quantità fissa | Il conto è semplice | Annulla i colpi piccoli e ripetuti: bruciatura, frecce, cerchi |

*   **B, rejected by author:** raggiunto il massimo, gli oggetti difensivi non
    servirebbero più.
*   **C, rejected by author:** cancellerebbe quasi del tutto i danni nel tempo.

### Chi ferma un muro (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Solo i nemici** | Tu e il tuo gruppo lo attraversate | Protegge chi scappa e chi cura | In uno spazio stretto dà un vantaggio netto a chi lo lancia |
| **B. Tutti** | Ferma anche chi l'ha lanciato e i compagni | Chiede attenzione, vantaggio più equilibrato | Un compagno distratto può bloccare la propria squadra |

*   **B, rejected by author:** un errore di chi lancia danneggerebbe i compagni.

### Come si registra il tier (scelta: C)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Una scheda e un moltiplicatore** | Il tier è nell'oggetto posseduto. I valori del tier 1 crescono di una percentuale uguale per tutti | Una scheda per oggetto, un solo numero da bilanciare | Un oggetto che deve crescere in modo diverso dagli altri |
| **B. Una scheda e tre valori** | Il tier è nell'oggetto posseduto. La scheda scrive `health = [110, 150, 200]` | Ogni oggetto cresce a modo suo, senza ripetere le spell | Più numeri da scrivere e tenere coerenti |
| **C. Una scheda per tier** | Spada 1, 2 e 3 sono tre oggetti distinti | Nessuna colonna in più nel database | Tre schede per ogni oggetto, con le stesse spell ripetute |

*   **A, rejected by author:** nessun oggetto potrebbe crescere diversamente dagli
    altri.
*   **B, rejected by author:** l'autore vuole tre oggetti distinti, e il tier
    andrebbe salvato nel database.
*   Il difetto della C, le spell ripetute, è risolto dal campo `like`.

### Come si salvano le spell scelte (scelta: B)

| Opzione | Come funziona | Quando non funziona |
|---|---|---|
| **A. La posizione nell'elenco** | Il database ricorda "la seconda" | A ogni riordino delle spell le scelte vanno azzerate |
| **B. Il nome della spell** | Il database ricorda la `key`. Se non esiste più, si usa la prima | Rinominare una spell nel codice fa perdere la scelta |

### Scelte minori

| Alternativa scartata | Perché |
|---|---|
| Un attributo diverso per ogni tipo di spell, come `#[projectile]` o `#[channel]` | Le caratteristiche si combinano. Un proiettile canalizzato in movimento non saprebbe quale usare |
| Un solo attributo per buff e debuff | La struttura dietro è già una sola. Servirebbe un campo in più per ogni effetto |
| Effetti che si accumulano senza limite, o un limite per ogni autore | Dieci maghi sullo stesso bersaglio lo eliminerebbero con le sole bruciature |
| Proiettili calcolati dal client | Un client modificato potrebbe dire di aver colpito chiunque |
| Un sistema separato per le zone a terra | I passi ripetuti delle spell fanno già lo stesso lavoro |
| Un muro come ostacolo della mappa | I percorsi andrebbero ricalcolati per tutti a ogni lancio |
| Ripetere la Q al posto di un attacco automatico | Con la Q in ricarica il personaggio resterebbe fermo |
| Focus Fire ed Escalation anche contro nemici e drago | Il drago diventerebbe più resistente quando lo affronta un gruppo |
| Una difesa per ogni elemento | Più numeri da capire. Fisico e magico bastano |

## Punti da non sbagliare

*   **Ordine in un passo del server:** effetti nel tempo, ricariche e mana, lanci,
    canalizzazioni, passi delle spell, proiettili, attacchi automatici, spostamenti,
    minaccia, morti. Lo stesso ordine sempre, o i test non sono ripetibili.
*   **Un numero nuovo si prova.** Il danno di un duello si misura in
    `crates/rules/tests/balance.rs`, una battaglia intera con il simulatore di
    [arena3d.md](arena3d.md#il-simulatore).
