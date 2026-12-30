# Combattimento: ruoli, armi, statistiche e attacco automatico

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-25

--------------------------------------------------------------------------------

## Overview

Ogni personaggio combatte con ciò che indossa. Oggi le armi hanno tre spell fisse
e i vestiti differiscono solo per vita e potenza, quindi tutti giocano in modo
simile. Con questo lavoro l'equipaggiamento crea tre ruoli: chi resiste (tank),
chi fa danni e chi cura.

Le armi diventano sei, quasi tutte con più spell tra cui scegliere. Si aggiungono
statistiche visibili, mana per lanciare le spell e un attacco automatico. Nemici e
drago seguono le stesse regole del giocatore.

## The Problem

1.  **Nessuna scelta sulle armi.** Q, W ed E sono fisse. Due persone con la spada
    giocano nello stesso modo.
2.  **Non esistono ruoli.** Cuoio e piastre offrono le stesse spell. Una persona
    non può proteggere le altre, e il Bastone sacro cura quasi soltanto chi lo
    impugna. Nelle battaglie 10 contro 10 vince chi fa più danni.
3.  **Le statistiche sono poche e nascoste.** Ci sono vita, potenza e velocità.
    La potenza aumenta insieme danni e cure, quindi chi fa più danni cura anche
    meglio. Non c'è una finestra che le mostri.
4.  **Tra una spell e l'altra non si fa niente.** Il clic su un nemico ripete la
    spell Q. La prima versione aveva escluso un attacco automatico separato,
    dicendo di riconsiderarlo se le pause fossero state troppo lunghe.
5.  **Il linguaggio delle spell è troppo povero.** Conosce danno, cura, stati e
    rimozione dei debuff. Bruciature, scudi, spinte, scatti e muri non si possono
    scrivere.

### Rischi da tenere presenti

*   **Quantità.** Le tabelle qui sotto contano 47 spell, circa 35 delle quali
    nuove o rifatte. Ognuna richiede icona, suono, effetto a schermo e valori da
    bilanciare. Il lavoro va diviso in fasi giocabili, non consegnato tutto
    insieme.
*   **Controllo contro divertimento.** Una mazza fatta solo per bloccare gli altri
    è utile alla sua squadra e noiosa per chi la subisce. L'immunità attuale,
    3 secondi dopo uno stordimento, non copre rallentamenti, spinte e silenzi.
*   **Guaritore da solo.** Fuori da un gruppo non ha nessuno da curare. Senza una
    spell offensiva non riuscirebbe a giocare in solitaria.
*   **Equilibrio già misurato da rifare.** Vita del drago e danni erano calcolati
    senza difesa, mana e attacco automatico.

## Goals

### Sistema delle spell

Una spell si descrive combinando poche caratteristiche indipendenti. Ogni
combinazione sensata deve funzionare senza scrivere codice apposta.

*   **Mira:** su un personaggio, in una direzione, su un punto a terra, oppure
    attorno a sé senza mirare.
*   **Chi colpisce:** il personaggio giusto sotto il mouse, altrimenti quello
    selezionato, altrimenti come prima: il più vicino al mouse, se stessi per le
    cure, il punto del mouse. Una spell a terra o in una direzione mira a dove si
    trova il selezionato, se è a tiro. Scatti e teletrasporti seguono sempre il
    mouse. La scelta è del client: il server riceve solo punto e bersaglio.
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

I buff e i debuff possono cambiare danni fatti e subiti, cure fatte e ricevute,
difese, velocità di movimento e di attacco. I debuff si tolgono agli alleati
(purificazione) e i buff si tolgono ai nemici (dissoluzione).

Il controllo dei nemici segue questa tabella, uguale per giocatori e nemici:

| Controllo | Camminare | Lanciare spell | Attacco automatico | Spell di movimento |
|---|---|---|---|---|
| Stordimento (stun) | No | No | No | No |
| Radici (root) | No | Sì | Sì, se il bersaglio è a tiro | No |
| Silenzio (silence) | Sì | No | Sì | No |
| Rallentamento (slow) | Più piano | Sì | Sì | Sì |
| Spinta o trazione | No, finché dura | No, finché dura | No, finché dura | No, finché dura |

### Armi

*   Sei armi. Tutte tranne la Lancia del drago fanno scegliere tra due spell Q e
    tra due o tre spell W. La E è una sola.
*   La scelta si fa dalla scheda dell'arma, fuori dal combattimento, e resta
    salvata.

**Spada** (danni da vicino)

| Tasto | Spell | Che cosa fa |
|---|---|---|
| Q | Affondo | Colpisce un solo nemico e per qualche secondo riduce le cure che riceve |
| Q | Fendente | Colpisce tutti davanti a te |
| W | Fendente verticale | Colpo dritto in avanti, danneggia e stordisce |
| W | Turbine | Gira tre volte avanzando nella direzione scelta e danneggia chi incontra |
| E | Lama furiosa | Per qualche secondo potenzia spell e attacchi automatici |

**Arco** (danni da lontano)

| Tasto | Spell | Che cosa fa |
|---|---|---|
| Q | Freccia perforante | Freccia in avanti che riduce la difesa |
| Q | Tripla freccia | Tre frecce a ventaglio che rallentano |
| W | Freccia del cielo | Cade dall'alto e stordisce |
| W | Frecce esplosive | Per qualche secondo ogni freccia fa più danni ed esplode in 3 caselle |
| W | Mano veloce | Per qualche secondo gli attacchi automatici sono molto più rapidi |
| E | Pioggia di frecce | Tante frecce dall'alto. Con Frecce esplosive attive, esplodono |

**Bastone di fuoco** (danni ad area, arma nuova)

La **bruciatura** è un debuff nuovo che toglie vita nel tempo.

| Tasto | Spell | Che cosa fa |
|---|---|---|
| Q | Palla di fuoco | Vola in avanti, danneggia e brucia |
| Q | Pozza di fuoco | Resta a terra in un punto e brucia chi ci sta sopra |
| W | Muro di fuoco | Resta fermo e respinge chi prova ad attraversarlo |
| W | Lingua di fuoco | Fiamme continue in un cono. Si cammina durante il lancio, più lentamente |
| E | Meteorite | Cade dal cielo, molti danni in un'area |

**Bastone sacro** (guaritore)

| Tasto | Spell | Che cosa fa |
|---|---|---|
| Q | Tocco di luce | Cura un alleato, o te se non ne punti uno |
| Q | Luce | Danneggia un nemico e cura un po' l'alleato ferito più vicino |
| W | Cerchio sacro | Area a terra che cura nel tempo gli alleati. Chi è dentro riceve cure più forti |
| W | Scudo sacro | Scudo su un alleato, che assorbe danni |
| E | Miracolo | Cura molto tutti gli alleati vicini e toglie i loro debuff |

**Mazza** (controllo dei nemici, arma nuova)

| Tasto | Spell | Che cosa fa |
|---|---|---|
| Q | Colpo pesante | Colpisce un nemico, lo rallenta e riduce i danni che fa |
| Q | Onda d'urto | Cono davanti a te che spinge indietro |
| W | Catena | Tira verso di te un nemico lontano |
| W | Pestone | Blocca a terra i nemici vicini: non si muovono, ma possono lanciare spell |
| E | Terremoto | Area ampia che stordisce tutti i nemici |

La mazza fa pochi danni: il suo valore è rendere utili gli altri.

**Lancia del drago.** Conserva Artiglio, Scaglie e Soffio di fuoco, adattati a mana
e bruciatura.

### Elmi, armature e scarpe

*   Tre famiglie: **piastre** per il tank, **cuoio** per i danni, **stoffa** per
    il guaritore. La stoffa è nuova. Le famiglie si possono mescolare.
*   Ogni pezzo fa scegliere tra tre spell: una comune a tutte le famiglie e due
    del proprio ruolo.

| Pezzo | Comune | Piastre (tank) | Cuoio (danni) | Stoffa (guaritore) |
|---|---|---|---|---|
| Elmo (R) | **Scudo arcano:** scudo e mana | **Provocazione:** i nemici del mondo vicini attaccano te. **Ruggito:** i nemici vicini perdono i buff e non possono lanciare spell | **Grido di guerra:** più danni. **Purificazione:** toglie i tuoi debuff | **Purezza:** toglie i debuff agli alleati vicini. **Ispirazione:** ridà mana agli alleati vicini |
| Armatura (D) | **Cerchio di protezione:** area a terra, più difesa e nessuna spinta per chi è dentro | **Pelle di pietra:** molta più difesa. **Spine:** chi ti colpisce subisce danni | **Sete di sangue:** recuperi vita con i danni che fai. **Adrenalina:** attacchi automatici più rapidi | **Rigenerazione:** cura nel tempo te e gli alleati vicini. **Barriera:** scudo agli alleati vicini |
| Scarpe (F) | **Scatto:** più velocità | **Carica:** corri in avanti, blocchi il primo nemico e guadagni difesa. **Passo pesante:** immune a rallentamenti e spinte | **Capriola:** breve scatto in una direzione. **Campo di gelo:** rallenta chi è vicino | **Passo di luce:** ti sposti all'istante di poco. **Scia:** più velocità anche agli alleati vicini |

Scudo arcano e Cerchio di protezione sono richiesti dall'autore. Il resto della
tabella, il Bastone sacro e la mazza sono proposte.

### Statistiche

*   Ogni personaggio ha: vita, rigenerazione della vita, mana, rigenerazione del
    mana, danni, cure, difesa fisica, difesa magica, velocità di movimento,
    velocità di attacco.
*   Danni e cure sono separati. Vestirsi da danni non rende anche buoni guaritori.
*   Nell'inventario un'icona **i** apre una finestra con ogni valore e da dove
    viene: base, oggetti, effetti attivi.
*   Lo stesso oggetto esiste in tre livelli di qualità (tier 1, 2 e 3). Un tier più
    alto dà valori più alti e ha un aspetto diverso. Le spell restano le stesse.

### Mana

*   Le spell consumano mana, che ha un massimo e torna da solo.
*   Senza mana si può sempre combattere con l'attacco automatico.
*   Si parte dal mana già presente nel gioco, dove le Q sono gratuite.

### Attacco automatico

*   **Spazio** porta il personaggio verso il nemico e lo attacca finché cade o
    arriva un altro ordine. Vale per il nemico selezionato, o per il più vicino al
    mouse se non ce n'è uno.
*   Anche il clic sinistro attacca. Nelle impostazioni si sceglie se basta un clic
    o ne servono due. Con due, il primo seleziona soltanto.
*   Danni, gittata e velocità dipendono dall'arma. L'attacco non consuma mana e
    sostituisce la ripetizione automatica della Q.

### Nemici e drago

*   Hanno le stesse statistiche del giocatore, mana compreso, e lo stesso attacco
    automatico.
*   Possono usare qualsiasi spell di questo documento, senza codice riservato.
*   I tre nemici piccoli ricevono spell nuove e un ruolo: goblin tank, arciere
    danni, sciamano guaritore.

### Equilibrio tra gruppi

*   Subire più volte lo stesso tipo di controllo ne accorcia la durata, fino
    all'immunità.
*   **Focus Fire:** più avversari colpiscono la stessa persona, più lei resiste.
*   **Escalation ad area:** un colpo che prende almeno 3 persone fa più danni.

### Limiti misurabili

*   Cinque persone attente, con chi protegge e chi cura, abbattono il drago in 2-4
    minuti con l'equipaggiamento di tier 2 o 3.
*   Senza chi cura il drago non cade, nemmeno in cinque con il tier 3.
*   Un duello senza cure dura 5-25 secondi a parità di tier. Chi cura resiste più a
    lungo, ma non per sempre.
*   `crates/rules/tests/balance.rs` prova questi limiti con persone simulate.
*   Su un singolo bersaglio, Pioggia di frecce con Frecce esplosive fa al massimo
    il doppio della sola Pioggia.
*   In una battaglia nessuno resta senza poter agire per più di 4 secondi su 10.
*   Con 20 persone che combattono, il 99% dei passi del server dura meno di 8
    millisecondi. Un passo ne ha a disposizione 16,7.
*   Restano validi i 60 fotogrammi al secondo a 1920x1080 sul Mac M1.

## Non-Goals

*   **Scambio tra giocatori e perdita degli oggetti alla morte.** Sono nei documenti
    del [mercato](mercato.md) e del [loot](loot.md). Qui si prepara solo ciò che serve:
    oggetti unici con le loro scelte.
*   **Classi fisse.** Il ruolo dipende solo da ciò che si indossa.
*   **Livelli di esperienza e talenti.**
*   **Colpi critici, schivata casuale e resistenze a singoli elementi** come fuoco
    o gelo. Renderebbero più difficile capire e bilanciare i danni. I tipi di danno
    sono solo due: fisico e magico.
*   **Creazione degli oggetti.** È nel documento della città e del crafting. Qui si
    decide solo che cosa dà ogni tier.
*   **Vestiti visibili sul personaggio.** Cambia solo l'arma. In battaglia un tank
    non si distingue quindi da un guaritore guardandone i vestiti.
*   **Nuovi tipi di nemici.** I tre attuali e il drago vengono adattati.

## Open Questions

Nessuna. L'ultima era se il forziere dà ancora la Lancia del drago già pronta. Il
lavoro sulla città ha registrato la decisione: no, si ottiene solo creandola, e il
forziere dà al suo posto cinque scaglie di drago. Il cambio è descritto in
[city.md](city.md).

## Critical User Journeys (CUJs)

### CUJ 1: Scegliere come usare un'arma

*   **Given**: Il giocatore è fuori dal combattimento con l'arco equipaggiato.
*   **When**: Apre la scheda, sceglie Tripla freccia e Frecce esplosive, poi esce e
    rientra nel gioco online.
*   **Then**: Q e W lanciano le spell scelte, e le scelte sono ancora lì al
    rientro.

### CUJ 2: Combinare due spell

*   **Given**: Il giocatore ha l'arco con Frecce esplosive e mana sufficiente.
*   **When**: Lancia Frecce esplosive e subito dopo Pioggia di frecce su un gruppo.
*   **Then**: Le frecce esplodono e colpiscono anche chi è vicino, entro il limite
    di danno stabilito. Finito l'effetto, le frecce tornano normali.

### CUJ 3: Finire il mana

*   **Given**: Il giocatore combatte e non ha mana per la W.
*   **When**: Preme W, poi Spazio.
*   **Then**: La W non parte e un avviso spiega perché. Con Spazio il personaggio
    raggiunge il nemico e lo colpisce, mentre il mana torna.

### CUJ 4: Curare un gruppo

*   **Given**: Tre persone sono in gruppo. Una ha il Bastone sacro e la stoffa.
*   **When**: Un compagno viene ferito e il guaritore gli lancia Tocco di luce e
    Scudo sacro.
*   **Then**: Il compagno recupera vita e lo scudo assorbe i danni prima della vita.
    Chi non è del gruppo non riceve nulla.

### CUJ 5: Controllare una battaglia

*   **Given**: In una battaglia una persona ha la mazza e le piastre.
*   **When**: Tira un avversario con Catena e lancia Terremoto, mentre un compagno
    usa subito dopo uno stordimento sullo stesso bersaglio.
*   **Then**: Il bersaglio resta bloccato, ma non oltre il limite stabilito. Chi è
    in un Cerchio di protezione non può essere spinto né tirato.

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

*   **Given**: Un avversario sputa Lingua di fuoco mentre cammina rallentato.
*   **When**: Il giocatore lo silenzia con Ruggito. Più tardi prova a fare lo stesso
    contro Turbine, che non è interrompibile.
*   **Then**: Lingua di fuoco finisce subito. Turbine continua fino in fondo, ma chi
    lo usa resta silenziato e dopo non può lanciare altro.

### CUJ 9: Capire che cosa si ha addosso

*   **Given**: Un mago ha messo due livelli di Bruciatura su un avversario, che il
    giocatore ha selezionato.
*   **When**: Il giocatore passa il mouse sull'icona sotto il badge dell'avversario.
*   **Then**: Legge nome, danni al secondo, livelli, tempo rimasto e che si può
    purificare. Quando l'effetto finisce, icona e riquadro spariscono.

## Technical Plan

### Idea di fondo

Oggi ogni spell è una scheda di dati letta da un solo motore, che non sa se a
lanciarla è un giocatore, un nemico o il drago. Questa struttura resta. Il piano
aggiunge alla scheda le caratteristiche che mancano e al motore il codice per
eseguirle, una volta sola. Le spell nuove restano file di poche righe con
`#[spell]`.

Ogni caratteristica è un campo separato con un valore predefinito. Chi non la usa
non la scrive, quindi le spell attuali restano leggibili.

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
    E --> V["Difese, scudo, vita, buff, debuff, spostamenti"]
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

Negli ultimi 0,25 secondi di lancio un ordine di camminare non annulla, come oggi.

### Come si scrive una spell

Campi nuovi di `#[spell]`, oltre a quelli attuali:

| Campo | Valori | Se manca |
|---|---|---|
| `mana` | Numero | Errore: va sempre scritto, anche `0.0` |
| `school` | `Physical`, `Magic` | Errore se la spell fa danno |
| `delivery` | `Area`, `projectile(velocità, larghezza)`, `piercing(velocità, larghezza)`, `fan(quanti, gradi, velocità, larghezza)` | `Area` |
| `channel` | Secondi | Nessuna canalizzazione |
| `interruptible` | `true`, `false` | `true` |
| `walk` | `Still`, `Slowed(0.4)`, `Free` | `Still`, oppure `Free` se la spell è istantanea |
| `stand` | Secondi fermo dopo la partenza | `0.0` |
| `motion` | `dash(caselle, secondi)`, `blink(caselle)` | Chi lancia non si sposta |
| `is_arrow` | `true`, `false` | `false`. Serve a Frecce esplosive |

Schema di quattro spell molto diverse tra loro. I valori sono indicativi:

```rust
// Canalizzata, interrompibile, si cammina più piano.
#[spell(
    key = "fire_tongue", name = "Lingua di fuoco",
    school = Magic, mana = 30.0, cooldown = 12.0, cast_time = INSTANT,
    channel = 2.5, walk = Slowed(0.4),
    targeting = Direction, look = Fire,
    steps = repeat::<10>(0.25, cone(5.0, 50.0), &[damage(14.0), inflict(Burning)]),
)]
pub struct FireTongue {}

// Proiettile: colpisce il primo nemico che incontra.
#[spell(
    key = "fireball", name = "Palla di fuoco",
    school = Magic, mana = 0.0, cooldown = RHYTHM, cast_time = QUICK,
    delivery = projectile(12.0, 0.4), range = 9.0,
    targeting = Direction, look = Fire,
    steps = [hit(Shape::Unit, &[damage(40.0), inflict(Burning)])],
)]
pub struct Fireball {}

// Resta a terra e respinge.
#[spell(
    key = "fire_wall", name = "Muro di fuoco",
    school = Magic, mana = 35.0, cooldown = 18.0, cast_time = NORMAL,
    targeting = Ground, range = 7.0, look = Fire,
    steps = repeat::<50>(0.1, wall(5.0, 0.6), &[repel(1.0), inflict(Burning)]),
)]
pub struct FireWall {}

// Scatto che blocca il primo nemico.
#[spell(
    key = "charge", name = "Carica",
    school = Physical, mana = 20.0, cooldown = 14.0, cast_time = INSTANT,
    stand = 0.1, motion = dash(5.0, 0.25),
    targeting = Direction, look = Slash,
    // Il primo nemico toccato subisce danno e un debuff. Chi lancia riceve un buff.
    steps = [first_touched(&[damage(30.0), inflict(Rooted), to_caster(Hardened)])],
)]
pub struct Charge {}
```

Funzioni nuove per gli effetti, accanto a `damage`, `heal`, `inflict`, `grant` e
`cleanse`: `to_caster(buff)` per chi lancia, `push(caselle)`, `pull(caselle)`, `repel(caselle)`, `restore_mana(n)`,
`purge()` per togliere i buff ai nemici, `taunt(secondi)`.

La descrizione che il giocatore legge continua a nascere dai dati. Dice anche tipo
di danno, mana, canalizzazione, se è interrompibile e come ci si muove.

### Buff e debuff

Ogni effetto si definisce una volta sola, con i suoi valori standard. Le spell lo
richiamano per nome e, se serve, ne cambiano i valori.

Restano i due attributi attuali, `#[buff]` e `#[debuff]`. Dietro c'è già una sola
struttura, `StatusDef`, quindi un attributo unico non toglierebbe codice e
chiederebbe un campo in più ogni volta.

Tutti i campi nuovi sono facoltativi:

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
| `heal_dealt`, `heal_taken`, `physical_defence`, `magic_defence`, `attack_speed` | Cambi in percentuale, oltre a `dealt`, `taken` e `speed` attuali | `0.0` |
| `shield`, `lifesteal`, `reflect`, `immune_to`, `arrow_burst` | Effetti speciali | Nessuno |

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

// Quando finisce, per 6 secondi non si può riceverne un'altra.
#[debuff(
    key = "wounded", name = "Ferita aperta", duration = 5.0,
    heal_taken = -0.4, immunity = 6.0,
)]
pub struct Wounded {}

#[debuff(key = "silenced", name = "Silenzio", duration = 2.0, silence = true)]
pub struct Silenced {}
```

Nelle spell:

```rust
inflict(Burning)                              // valori standard
inflict(Burning.dealing(20.0))                // 20 danni al secondo
inflict(Burning.dealing(20.0).lasting(6.0))   // e dura 6 secondi
to_caster(Barrier.shielding(150.0))           // scudo da 150
```

`dealing`, `healing`, `shielding` e `lasting` valgono anche dentro `impl Action`.
Nome, icona, tipo e accumulo non si cambiano da una spell: chi vede l'icona deve
sapere di che effetto si tratta. Se serve altro, si crea un nuovo effetto.

Regole di accumulo:

*   Ogni applicazione aggiunge un livello e rinnova la durata di tutti. Al massimo
    dei livelli il più debole lascia il posto, se quello nuovo è più forte.
*   Il massimo vale **per bersaglio**, non per autore. Dieci maghi sullo stesso
    nemico arrivano a 3 bruciature in tutto.
*   Uno stesso lancio aggiunge al massimo un livello per bersaglio. Altrimenti
    Lingua di fuoco, che colpisce 10 volte, arriverebbe da sola al massimo in meno
    di un secondo.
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

danno = valore della spell x statistica danni
        x (1 + cambi al danno fatto) x (1 + cambi al danno subito)
        x riduzione della difesa fisica o magica
        x Focus Fire x Escalation ad area (solo tra giocatori)
      -> prima lo scudo, poi la vita

cura  = valore della spell x statistica cure
        x (1 + cambi alle cure fatte) x (1 + cambi alle cure ricevute)
```

*   La riduzione della difesa è 100 / (100 + difesa). Con 50 di difesa si subisce il
    67% dei danni, con 100 il 50%, con 200 il 33%. Vale anche per i danni nel tempo.
*   La difesa non scende sotto zero. Giocatori, nemici e drago ne hanno sempre un
    po' anche senza oggetti: altrimenti Freccia perforante, che la riduce in
    percentuale, non avrebbe effetto su chi parte da zero.
*   La finestra **i** e la scheda dell'oggetto mostrano la difesa insieme alla
    percentuale di danni evitati.
*   La `power` attuale si divide in `damage` e `healing`.
*   I limiti attuali alla somma dei cambi, da -75% a +200%, valgono anche per le
    cure. La velocità non scende sotto il 20%.
*   Mana e vita tornano una volta al secondo. Il mana torna anche in combattimento,
    più piano.
*   La finestra **i** usa lo stesso calcolo delle regole, che restituisce ogni voce
    separata. Quello che si legge è quindi quello che viene applicato.

### Proiettili, zone e spostamenti

**Proiettili.** Il server li muove a ogni passo e controlla chi tocca il tratto
percorso, così un proiettile veloce non salta nessuno. Si fermano sul primo
bersaglio, oppure lo attraversano se sono `piercing`. Con `fan` partono insieme a
ventaglio, e ogni bersaglio può essere colpito da uno solo. I client ricevono soltanto
partenza, direzione e fine: la posizione si calcola dal tempo.

**Zone.** Sono spell mirate a terra con passi ripetuti, come la Pioggia di frecce
attuale. Non serve un secondo sistema. Un buff legato alla zona dura poco più di un
passo, quindi sparisce quando si esce. I passi che non toccano nessuno non mandano
messaggi ai client.

**Spostamenti.** Scatti, spinte e trazioni usano un unico componente `Shove`, con
direzione, velocità e tempo rimasto. Si fermano contro gli ostacoli. Chi è spinto
non cammina e non lancia. Un personaggio con radici può essere spinto.

**Muro.** È una zona larga di traverso che respinge ogni decimo di secondo verso il
lato da cui si arriva. Respinge e brucia solo i nemici: chi lo lancia e il suo
gruppo, o la sua squadra in battaglia, lo attraversano senza danni. Un nemico che
cammina non passa, nemmeno con Scatto. Capriola e Passo di luce lo superano. Il muro non può toccare le basi delle battaglie.

**Frecce esplosive.** L'esplosione nasce su ogni nemico colpito da una freccia. In
ogni passo un personaggio subisce al massimo un'esplosione. Aumento di danno ed
esplosione, sommati, valgono al più quanto la freccia normale. Il limite del doppio danno è quindi garantito dalla regola, non dal
bilanciamento.

### Armi e oggetti

```rust
#[item(
    key = "sword", name = "Spada", tier = 1, slot = Weapon,
    attack = melee(Physical, 28.0, 1.0),   // danno, secondi tra due colpi
    spells = [[Thrust, Slash], [Cleave, Whirlwind], [FuriousBlade]],
)]
pub struct Sword {}

#[item(
    key = "plate_helmet", name = "Elmo di piastre", tier = 1, slot = Helmet,
    health = 150.0, physical_defence = 20.0, magic_defence = 10.0,
    spells = [ArcaneShield, Taunt, Roar],
)]
pub struct PlateHelmet {}
```

**Tier.** Spada 1, 2 e 3 sono tre oggetti distinti, ognuno con la propria scheda. Il
campo `like` copia da un'altra scheda tutto ciò che non si riscrive, quindi le spell
restano scritte una volta sola:

```rust
#[item(
    key = "sword_2", name = "Spada", tier = 2, like = Sword,
    attack = melee(Physical, 36.0, 1.0), damage = 0.1,
)]
pub struct Sword2 {}
```

*   `like` resta leggibile nella scheda, come `Option<ItemId>`: il menu degli
    artigiani lo usa per riunire i tre tier sotto una voce sola. Deve indicare
    sempre il tier 1, mai una scheda che a sua volta copia da un'altra. Lo controlla
    il compilatore.
*   `tier` è facoltativo, perché alcuni materiali non ne hanno uno. Per armi e
    vestiti è obbligatorio.
*   Le schede di Bastone di fuoco, Mazza e stoffa scrivono anche la propria
    `recipe`. Senza, gli artigiani non le mostrano.
*   Il tier 1 tiene le key già pubblicate, come `sword`. Gli oggetti dei personaggi
    esistenti diventano quindi tier 1 senza toccare il database.
*   Le key oggi accettano solo lettere minuscole e `_`. Da ora anche le cifre.
*   Un test controlla che i tre tier di un oggetto abbiano lo stesso posto e le
    stesse spell, e che nessun valore scenda salendo di tier.
*   Le ricariche dei giocatori sono legate al tasto. Chi cambia arma, o sceglie
    un'altra spell su quel tasto, aspetta i secondi che mancavano. Quelle dei nemici,
    che non hanno tasti, sono legate alla spell.

*   Un'arma ha un gruppo di spell per Q, uno per W e uno per E. Un vestito ha un
    gruppo solo. Il compilatore rifiuta gruppi vuoti o in numero sbagliato.
*   L'oggetto posseduto ricorda una scelta per ogni gruppo.

**Oggetti unici.** Ogni oggetto posseduto è un esemplare a sé, con un numero che lo
segue da un proprietario all'altro. Esiste già (`serial`, chiave della tabella
`items`).

*   Le spell scelte appartengono all'oggetto, non a chi lo indossa. Chi lo toglie e
    lo rimette le ritrova. Chi lo riceve da un'altra persona trova quelle scelte dal
    proprietario precedente, e può cambiarle.
*   Il database salva il nome della spell scelta, uno per gruppo, al posto del
    numero attuale. Così riordinare o aggiungere spell non tocca le scelte fatte.
*   La migrazione traduce le scelte esistenti da numero a nome. Se una spell non è
    più tra quelle dell'oggetto, vale la prima del gruppo. Succede una volta sola a
    chi oggi ha scelto, per esempio, Pelle di pietra sul cuoio.
*   Un oggetto creato mostra nella scheda **Creato da** e il nome di chi l'ha fatto,
    che non cambia più. Il dato si salva insieme all'oggetto. Come viene scritto è
    nel documento su città e crafting. Oggetti trovati o iniziali non lo mostrano.
*   Le ricariche restano legate al personaggio. Altrimenti due persone potrebbero
    passarsi un oggetto per usare due volte la stessa spell.
*   La mano mostra l'arma come oggi. Bastone di fuoco e Mazza hanno la propria
    immagine, obbligatoria per compilare.

### Errori scoperti prima di avviare il gioco

`#[spell]`, `#[item]`, `#[buff]` e `#[debuff]` rifiutano di compilare quando:

*   una spell o un effetto nel tempo fa danno senza `school`;
*   manca `mana`;
*   un passo avviene dopo la fine della canalizzazione;
*   `interruptible = false` è scritto su una spell senza lancio né canalizzazione;
*   un proiettile non ha `range`, o la mira non è una direzione;
*   `first_touched` è usato senza `motion`;
*   una spell ha un `impl Action` ma non una `note`;
*   uno stordimento dura più di 1,8 secondi, anche quando una spell ne cambia la
    durata;
*   un effetto di controllo ha `immunity` o `max_stacks`;
*   un'arma non ha `attack`, o un vestito ce l'ha.

### Attacco automatico

*   È un componente del personaggio con bersaglio e tempo al prossimo colpo. Danno,
    tipo, gittata e ritmo vengono dall'arma, o dalla scheda per i nemici.
*   L'ordine `Attack` esiste già: insegue il nemico e ripete la Q. Ora insegue allo
    stesso modo ma usa l'attacco automatico.
*   Il colpo parte solo da fermi. Durante lancio e canalizzazione è sospeso, poi
    riprende da solo.
*   I buff possono cambiarne ritmo e danno. Con l'arco i colpi contano come frecce,
    quindi con Frecce esplosive esplodono.
*   Il client manda soltanto il bersaglio. Spazio, clic singolo e doppio clic
    producono lo stesso ordine. Il doppio clic vale entro 0,3 secondi.

### Nemici e drago

*   `#[enemy]` accetta le stesse statistiche, più `attack` e `mana`.
*   La scelta della spell controlla anche il mana. Se nessuna è adatta, il nemico
    usa l'attacco automatico.
*   La scelta impara a usare proiettili, zone, scudi e spell di movimento. Nemici
    con canalizzazione stanno fermi o camminano secondo la spell.
*   Il drago è immune a stordimento, radici, silenzio, provocazione, spinte e
    trazioni, muro di fuoco compreso. Subisce rallentamenti, danni nel tempo e
    debuff ai valori. L'immunità è un campo di `#[enemy]`,
    `immune_to = [Stun, Root, Silence, Taunt, Shove]`, quindi vale per qualsiasi
    boss futuro.
*   Contro il drago la mazza serve quindi a rallentarlo e a ridurne i danni con
    Colpo pesante, e a tenerlo su di sé con la minaccia, non con Provocazione.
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
| Moltiplicatore, su danni e cure | Base 1; Mazza, Campana di guerra e Incudine +0,2; Corazza di piastre +0,15; Elmo +0,1; Stivali +0,05: insieme 1,5 |
| Bonus fisso, per ogni nemico colpito | Colpo pesante e Ammaccatura +200, Onda d'urto +500, Catena, Pestone e Rimbalzo (solo il primo colpito) +400, Terra rotta +80 a battito |

*   Il bersaglio cambia solo se qualcuno lo supera del 20%.
*   Il moltiplicatore è una statistica degli oggetti, `threat`, come le altre. Il
    bonus è un campo di `#[spell]` con lo stesso nome: si aggiunge dopo il
    moltiplicatore, a ogni passo che colpisce, anche se uno scudo assorbe tutto.
*   Onda d'urto dà di più di Colpo pesante perché si ricarica in 4 secondi, non 1,2.
*   I danni nel tempo e quelli restituiti contano per chi li causa, senza bonus. La
    vita recuperata con Sete di sangue non conta.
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
*   Durante Provocazione il nemico attacca chi l'ha provocato, che intanto resta
    almeno pari al primo della lista: quando finisce, il nemico rimane su di lui
    finché un altro non lo supera.
*   Nei dungeon vale lo stesso per i nemici piccoli, con due eccezioni: chi protegge
    un compagno va da chi gli è più vicino e cede solo a Provocazione; chi vive nel
    buio del Faro attacca solo chi ha notato. I boss dei dungeon scelgono a modo loro.
*   La lista resta sul server. I client ricevono solo chi è il bersaglio (`Prey`) e
    mettono un "!" rosso sopra i nemici che attaccano il proprio giocatore.

### Gioco online e salvataggi

*   Il server decide tutto, come ora. Il client disegna e fa scorrere gli orologi.
*   Mana e statistiche complete arrivano solo al proprietario. La vita, i buff, lo
    scudo e il mana del bersaglio selezionato sono visibili a chi è vicino.
*   Client e server con schede diverse si rifiutano già a vicenda. I campi nuovi
    entrano nello stesso controllo.
*   Il database salva i nomi delle spell scelte per ogni oggetto. Non salva statistiche:
    si ricalcolano dagli oggetti.

### Interfaccia

*   Barra del lancio e barra della canalizzazione hanno colori diversi. Quella non
    interrompibile ha un bordo grigio.
*   Sotto silenzio o stordimento i tasti delle spell si spengono e mostrano
    l'icona del motivo. Con le radici si spengono solo le spell di movimento.
*   La scheda dell'oggetto mostra i gruppi Q, W ed E con le spell tra cui scegliere.
    È disegnabile anche fuori dall'inventario, perché la usa l'artigiano.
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
*   Prendono il posto delle scritte attuali sopra la barra della vita e sotto quella
    del drago.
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

### Dipendenze da altri lavori

*   **Party, selezione e mana:** sono in `main` dal commit `79f03b1`. Questo lavoro
    parte da lì e cambia tre cose. I nemici e il drago hanno anche loro il mana. Un
    lancio interrotto non lo consuma più, mentre oggi sì. Il clic sinistro, che
    oggi seleziona soltanto, può anche attaccare secondo l'impostazione scelta. Il
    clic destro su un nemico continua ad attaccare subito.
*   **Città e crafting:** condivide scheda dell'oggetto, inventario e database.
    Aggiunge un posto per gli attrezzi, che non danno spell né statistiche. La città
    è una zona sicura: chi è dentro non fa e non riceve danni, quindi nemmeno
    controlli, spinte, muri e attacchi automatici.
*   **Alture:** gli spostamenti forzati devono rispettare i dislivelli.

### Equilibrio tra gruppi

Tre regole evitano che vinca sempre chi è in più.

**Resistenza al controllo.** Decisa dall'autore. Ogni tipo di controllo conta per
conto suo: stordimento, radici, silenzio, spostamento.

*   Il primo dura per intero, il secondo metà, il terzo un quarto. Poi c'è
    immunità a quel tipo.
*   Il conto si azzera dopo 15 secondi senza subire quel tipo.
*   I rallentamenti restano fuori, perché non impediscono di agire.
*   Uno stordimento non può durare più di 1,8 secondi e uno spostamento più di 0,3.
    In questo modo stordimenti e spostamenti insieme restano sotto i 4 secondi.
*   Sostituisce l'immunità attuale di 3 secondi.
*   Limite accettato: tipi diversi si possono ancora concatenare. Radici e silenzio
    insieme lasciano solo l'attacco automatico.

**Focus Fire.** Più persone colpiscono lo stesso giocatore, meno danni riceve.

*   Contano gli avversari diversi che lo hanno colpito negli ultimi 5 secondi. I
    danni nel tempo non contano.
*   Dal terzo avversario in poi i danni ricevuti scendono del 5% ciascuno, fino a
    un massimo del 30%.

**Escalation ad area.** Un colpo che prende più persone fa più danni.

*   Se un singolo colpo tocca almeno 3 giocatori, i danni salgono del 5% per ogni
    giocatore dal terzo in poi, fino a un massimo del 25%.
*   Gli attacchi su un solo bersaglio non cambiano.

Focus Fire ed Escalation valgono solo tra giocatori, e contano solo giocatori.
Altrimenti il drago diventerebbe più resistente quando lo affronta un gruppo, e
colpire due goblin accanto a un avversario farebbe più male all'avversario. Sono
moltiplicatori a parte nel calcolo dei danni. Un'icona con il numero di avversari
mostra Focus Fire. Le percentuali sono un punto di partenza da provare.

## Alternatives Considered

Le prime sette sono decisioni dell'autore. I motivi riportati per le opzioni scartate
sono gli svantaggi mostrati al momento della scelta. L'ultima tabella raccoglie le
scelte minori, già comprese nel piano tecnico approvato.

### Limite al controllo (scelta: A)

| Opzione | Come funziona | Quando non funziona |
|---|---|---|
| **A. Effetti sempre più corti** | Ogni tipo conta per conto suo: intero, metà, un quarto, poi immunità | Tipi diversi si possono concatenare |
| **B. Immunità unica** | Finito un controllo, si è immuni a tutti per 3 secondi | Un controllo debole fa sprecare quello forte di un compagno |
| **C. Riserva di tempo** | Al massimo 4 secondi di controllo ogni 10 | Serve una barra in più. Un controllo può essere tagliato a metà senza che si capisca perché |

*   **B, rejected by author:** toglierebbe valore alla mazza proprio in gruppo.
*   **C, rejected by author:** aggiunge una barra e interruzioni difficili da
    spiegare. Contro gli attacchi di gruppo l'autore ha preferito aggiungere Focus
    Fire ed Escalation ad area.

### Dove si scrive il comportamento di una spell (scelta: C)

L'autore ha scelto la C: dati per tutte le spell, `impl Action` solo per la parte
che i dati non sanno esprimere.

L'esempio è sempre Carica: corri in avanti, blocchi il primo nemico toccato e
guadagni difesa. In più, se il nemico sta bruciando, subisce altri 40 danni.

**A. Solo dati, con condizioni.** Tutto sta nell'attributo.

```rust
#[spell(
    key = "charge", name = "Carica",
    school = Physical, mana = 20.0, cooldown = 14.0, cast_time = INSTANT,
    motion = dash(5.0, 0.25), targeting = Direction, look = Slash,
    steps = [first_touched(&[
        damage(30.0),
        inflict(Rooted),
        to_caster(Hardened),
        when(target_has(Burning), &[damage(40.0)]),
    ])],
)]
pub struct Charge {}
```

**B. Codice per ogni spell.** L'attributo tiene soltanto nome, tempi e costi.

```rust
#[spell(
    key = "charge", name = "Carica",
    school = Physical, mana = 20.0, cooldown = 14.0, cast_time = INSTANT,
    targeting = Direction, look = Slash,
)]
pub struct Charge {}

impl Action for Charge {
    fn run(cast: &mut Cast) {
        let Some(enemy) = cast.dash(5.0, 0.25).first_touched() else {
            return;
        };
        cast.damage(enemy, 30.0);
        cast.inflict(enemy, Rooted);
        cast.grant(cast.caster(), Hardened);
        if cast.has(enemy, Burning) {
            cast.damage(enemy, 40.0);
        }
    }
}
```

**C. Dati, e codice solo dove serve.** I dati descrivono la spell come in A. Una
spell può aggiungere un `impl Action` per la parte che i dati non sanno esprimere.
In quel caso `note` è obbligatoria, perché il gioco non può spiegare del codice.

```rust
#[spell(
    key = "charge", name = "Carica",
    school = Physical, mana = 20.0, cooldown = 14.0, cast_time = INSTANT,
    motion = dash(5.0, 0.25), targeting = Direction, look = Slash,
    steps = [first_touched(&[damage(30.0), inflict(Rooted), to_caster(Hardened)])],
    note = "Altri 40 danni se il nemico sta bruciando.",
)]
pub struct Charge {}

impl Action for Charge {
    fn on_hit(cast: &mut Cast, enemy: Target) {
        if cast.has(enemy, Burning) {
            cast.damage(enemy, 40.0);
        }
    }
}
```

| Opzione | Vantaggi | Quando non funziona |
|---|---|---|
| **A** | Descrizione, area mostrata a terra e scelta dei nemici nascono dagli stessi dati, quindi non possono sbagliare. Gli errori si vedono in compilazione | Un effetto mai previsto richiede prima di estendere il motore. Molte condizioni una dentro l'altra diventano difficili da leggere |
| **B** | Libertà totale, `if` ed `else` normali | Il programma non può leggere il codice per sapere che cosa fa. Descrizione, area a terra, durata e istruzioni per i nemici vanno scritte a mano per 47 spell e possono non corrispondere. Un'attesa a metà spell, come in una canalizzazione, non si scrive con una funzione che va dall'inizio alla fine |
| **C** | Le spell comuni restano sicure come in A, quelle speciali hanno `if` ed `else` | Una spell può stare in due punti. La nota scritta a mano può invecchiare, e i nemici non conoscono la parte in codice |

In B e C il codice gira solo sul server e usa funzioni limitate (`damage`,
`inflict`, `push`). Formule, difese e mana restano quindi uguali per tutti. Il
controllo che client e server abbiano le stesse schede non vede il codice.

*   **A, rejected by author:** un effetto non previsto obbligherebbe a cambiare il
    motore.
*   **B, rejected by author:** descrizioni, aree e istruzioni per i nemici andrebbero
    scritte a mano per ogni spell.

### Drago e controllo (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Immune** | Subisce solo rallentamenti e debuff ai valori | Lo scontro resta prevedibile e regolabile | Chi ha la mazza contro il drago serve a poco |
| **B. Durata ridotta** | Subisce tutto tranne spinte e trazioni, per un quarto del tempo | La mazza può interrompere un suo colpo | Con molti giocatori le interruzioni si sommano comunque |
| **C. Barra di resistenza** | Ogni controllo riempie una barra. Quando è piena, il drago cade per 3 secondi, poi la barra diventa più lunga | Tutto il gruppo collabora per un momento forte | È una meccanica solo del drago, da disegnare e spiegare |

*   **B, rejected by author:** in un gruppo numeroso il drago verrebbe interrotto di
    continuo.
*   **C, rejected by author:** è una meccanica in più usata da un solo nemico.

### Formula della difesa (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Rendimento calante** | Danno x 100 / (100 + difesa). Con 50 di difesa si subisce il 67% | Ogni punto vale quanto il precedente in resistenza totale. Nessuno diventa immune | Il numero da solo non dice quanto protegge: va mostrata la percentuale |
| **B. Percentuale diretta** | Ogni pezzo toglie una percentuale, con un massimo del 60% | Si legge subito | Gli ultimi punti valgono molto più dei primi. Oltre il massimo un oggetto non dà niente |
| **C. Sottrazione** | Ogni colpo perde una quantità fissa | Il conto è semplice | Annulla i colpi piccoli e ripetuti: bruciatura, frecce, Lingua di fuoco |

*   **B, rejected by author:** raggiunto il massimo, gli oggetti difensivi non
    servirebbero più.
*   **C, rejected by author:** cancellerebbe quasi del tutto i danni nel tempo.

### Chi respinge il muro di fuoco (scelta: A)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Solo i nemici** | Tu e il tuo gruppo lo attraversate | Protegge chi scappa e chi cura | In uno spazio stretto dà un vantaggio netto a chi lo lancia |
| **B. Tutti** | Respinge anche chi l'ha lanciato e i compagni | Chiede attenzione, vantaggio più equilibrato | Un compagno distratto può bloccare la propria squadra |

*   **B, rejected by author:** un errore di chi lancia danneggerebbe i compagni.

### Come si registra il tier (scelta: C)

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Una scheda e un moltiplicatore** | Il tier è nell'oggetto posseduto. I valori del tier 1 crescono di una percentuale uguale per tutti | Una scheda per oggetto, un solo numero da bilanciare | Un oggetto che deve crescere in modo diverso dagli altri |
| **B. Una scheda e tre valori** | Il tier è nell'oggetto posseduto. La scheda scrive `health = [150, 210, 280]` | Ogni oggetto cresce a modo suo, senza ripetere le spell | Più numeri da scrivere e tenere coerenti |
| **C. Una scheda per tier** | Spada 1, 2 e 3 sono tre oggetti distinti | Nessuna colonna in più nel database | 45 schede per 15 oggetti, con le stesse spell ripetute tre volte |

*   **A, rejected by author:** nessun oggetto potrebbe crescere diversamente dagli
    altri.
*   **B, rejected by author:** l'autore vuole tre oggetti distinti, e il tier
    andrebbe salvato nel database.
*   Il difetto della C, le spell ripetute, è risolto dal campo `like`.

### Vestiti già salvati (scelta: B)

L'autore ha chiesto che le spell scelte restino legate all'oggetto, anche quando
passa di mano. La A le cancellerebbe a ogni riordino. La C toglierebbe la divisione
per ruolo già approvata.

| Opzione | Come funziona | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Azzerare la scelta** | Cuoio e piastre già posseduti tornano alla prima spell | Il cambiamento più piccolo al database | Se in futuro si riordinano ancora le spell, va rifatto |
| **B. Salvare il nome della spell** | Il database ricorda la spell scelta, non la sua posizione. Se non esiste più, si usa la prima | Le spell si possono riordinare e sostituire liberamente | Rinominare una spell nel codice fa perdere la scelta |
| **C. Tenere le vecchie spell** | Cuoio e piastre conservano le due attuali e aggiungono le nuove in fondo | Nessuno perde niente | I ruoli si confondono: anche il cuoio avrebbe Pelle di pietra |

### Scelte minori

| Alternativa scartata | Perché |
|---|---|
| Un attributo diverso per ogni tipo di spell, come `#[projectile]` o `#[channel]` | Le caratteristiche si combinano. Un proiettile canalizzato in movimento non saprebbe quale usare |
| Un solo attributo per buff e debuff | La struttura dietro è già una sola. Servirebbe un campo in più per ogni effetto |
| Effetti che si accumulano senza limite, o un limite per ogni autore | Dieci maghi sullo stesso bersaglio lo eliminerebbero con le sole bruciature |
| Proiettili calcolati dal client | Un client modificato potrebbe dire di aver colpito chiunque |
| Un sistema separato per le zone a terra | I passi ripetuti delle spell attuali fanno già lo stesso lavoro |
| Muro di fuoco come ostacolo della mappa | I percorsi andrebbero ricalcolati per tutti a ogni lancio, e il muro non respingerebbe |
| Continuare a ripetere la Q al posto di un attacco automatico | Era la scelta della prima versione. Senza mana, o con la Q in ricarica, il personaggio resterebbe fermo |
| Focus Fire ed Escalation anche contro nemici e drago | Il drago diventerebbe più resistente quando lo affronta un gruppo |
| Una difesa per ogni elemento | Più numeri da capire. Fisico e magico bastano a distinguere spada e bastone |

## Detailed Implementation

Base di partenza: `main` al commit `79f03b1`. Tutti i numeri sono valori iniziali da
provare, non definitivi. I nomi dei file nuovi sono segnati con **(nuovo)**.

### Valori di partenza

La vita di un giocatore fa da misura. Di quella di un avversario con lo stesso
equipaggiamento, una Q toglie il 6-10%, una W circa il 20%, una E fino al 60-70%
se la si prende tutta. Le E più forti si vedono arrivare e si possono schivare.

*   **Le cure allungano uno scontro, non lo fermano.** Sono circa un quarto più
    deboli di prima, mentre molte spell che feriscono fanno quasi il doppio.
*   **Difesa spezzata prepara il colpo grosso.** Dimezza le difese e aumenta del 15%
    i danni subiti, così si sente anche contro la stoffa. La applicano Freccia
    perforante e Catena.
*   **Il drago chiede un gruppo con chi cura.** Il suo Ruggito ferisce tutti ogni 10
    secondi circa e non si può evitare. Il resto si schiva. Il tier 1 non
    basta, il tier 2 basta a chi schiva, il tier 3 perdona qualche errore.
*   **I nemici piccoli si battono anche senza spell.** Con il solo attacco automatico
    chi inizia batte un goblin, e chi ha il tier 3 ne batte due. Un gruppo di quattro
    vicino all'arena chiede di usare bene le spell.

Tempi misurati con persone simulate, che non esitano mai:

| Scontro | Risultato |
|---|---|
| Spada contro spada, tier 1 | 7 secondi |
| Arco o bastone di fuoco contro spada, tier 1 | 8 secondi |
| Spada contro mazza e piastre, tier 1 | 17 secondi |
| Spada, arco, bastone di fuoco contro chi cura, tier 1 | 12, 31, 54 secondi |
| Cinque contro cinque, tier 1 | 29 secondi |
| Drago: cinque con chi cura, tier 2 e 3 | Cade in 169 e 138 secondi |
| Drago: cinque con chi cura, tier 2, senza schivare | Vince in 60 secondi |
| Drago: cinque senza chi cura, tier 3 | Vince, con almeno il 42% di vita |

Le tabelle qui sotto hanno i valori di oggi.

**Personaggi**

| | Vita | Danni | Difesa fisica / magica | Velocità | Mana / rigenerazione | Attacco automatico | Spell |
|---|---|---|---|---|---|---|---|
| Giocatore | 1000 | 1,0 | 10 / 10 | 4,0 | 200 / 3,5 | Dall'arma | Dagli oggetti |
| Goblin | 400 | 0,5 | 30 / 10 | 3,2 | 60 / 2 | 25 ogni 1,2 s, a 2 | Colpo stordente, Colpo pesante, Fendente |
| Arciere | 300 | 0,5 | 10 / 10 | 3,0 | 80 / 2 | 22 ogni 1,2 s, a 8 | Mano veloce, Tripla freccia, Freccia |
| Sciamano | 380 | 0,5 | 10 / 25 | 2,8 | 100 / 3 | 20 ogni 1,3 s, a 6 | Cura, Scudo sacro, Maledizione |
| Drago | 110000 | 1,8 | 30 / 30 | 2,5 | 1000 / 20 | 60 ogni 1,5 s, a 3 | Ruggito, Soffio di fuoco, Colpo di coda, Artiglio. Sotto metà vita anche Pioggia di meteore |

**Spell di nemici e drago.** I danni vanno moltiplicati per la colonna "Danni".

| Spell e `key` | Ricarica | Effetto |
|---|---|---|
| Freccia `arrow` | 1,2 | 70 fisici |
| Maledizione `curse` | 6 | 100 magici, danni subiti +20% per 5 s |
| Colpo stordente `stunning_blow` | 10 | 140 fisici, stun 1,5 s |
| Cura `heal` | 10 | Cura 150 |
| Artiglio `claw` | 1,6 | 75 fisici, cono 3 di 60° |
| Soffio di fuoco `fire_breath` | 25 | 4 colpi da 110 magici ogni 0,4 s, Bruciatura, cono 8 di 60° |
| Colpo di coda `tail_sweep` | 12 | 260 fisici, stun 1 s, cerchio 4, dopo 0,8 s |
| Pioggia di meteore `meteor_rain` | 18 | 5 cerchi di raggio 2, 170 magici l'uno |
| Ruggito `roar` | 10 | 200 magici, danni subiti +25% per 6 s, cerchio 12 |

*   Le cure dello sciamano sono moltiplicate per 0,4. Per il giocatore partono da
    1,0.
*   La vita del giocatore torna come oggi: 3% al secondo, solo fuori dal
    combattimento. Il mana torna sempre, 3,5 volte più in fretta fuori dal
    combattimento.
*   Provocazione agisce solo sui personaggi guidati dal gioco, mai sui giocatori.

**Armi** (tier 1 / 2 / 3)

| Arma | Danno del colpo | Ritmo e gittata | Altro |
|---|---|---|---|
| Spada | 39 / 47 / 57 fisico | 1,0 s, 2 | Danni 0 / 8% / 17% |
| Arco | 34 / 41 / 49 fisico | 1,0 s, 8 | Danni 0 / 8% / 17% |
| Bastone di fuoco | 31 / 38 / 46 magico | 1,1 s, 7 | Danni 0 / 8% / 17% |
| Bastone sacro | 25 / 31 / 38 magico | 1,1 s, 7 | Cure 0 / 10% / 22% |
| Mazza | 31 / 38 / 46 fisico | 1,2 s, 2 | Vita 60 / 90 / 130, difesa fisica 6 / 9 / 13 |
| Lancia del drago | 33 / 40 / 47 fisico | 1,1 s, 3 | Danni 65% / 78% / 90% |

**Vestiti** (tier 1 / 2 / 3)

| Pezzo | Vita | Difesa fisica | Difesa magica | Altro |
|---|---|---|---|---|
| Elmo di cuoio | 50 / 70 / 95 | 3 / 5 / 8 | 3 / 5 / 8 | Danni 5% / 8% / 12% |
| Giacca di cuoio | 100 / 140 / 190 | 6 / 9 / 13 | 6 / 9 / 13 | Danni 10% / 15% / 21% |
| Stivali di cuoio | 30 / 45 / 60 | 3 / 5 / 8 | 3 / 5 / 8 | Velocità 10% / 11% / 12%, attacco 5% / 8% / 12% |
| Elmo di piastre | 115 / 160 / 215 | 12 / 18 / 26 | 8 / 12 / 17 | |
| Corazza di piastre | 230 / 320 / 430 | 24 / 36 / 50 | 16 / 24 / 34 | |
| Stivali di piastre | 75 / 110 / 145 | 12 / 18 / 26 | 8 / 12 / 17 | |
| Elmo di ghiaccio | 40 / 55 / 75 | 2 / 3 / 4 | 6 / 9 / 13 | Come il Cappuccio di stoffa, con la sola spell Blocco di ghiaccio |
| Cappuccio di stoffa | 40 / 55 / 75 | 2 / 3 / 4 | 6 / 9 / 13 | Cure 6% / 9% / 13%, mana 40 / 60 / 85, rigenerazione 0,4 / 0,6 / 0,9 |
| Tunica di stoffa | 80 / 110 / 150 | 4 / 6 / 9 | 12 / 18 / 26 | Cure 12% / 18% / 25%, mana 80 / 120 / 170, rigenerazione 0,8 / 1,2 / 1,7 |
| Sandali di stoffa | 25 / 35 / 50 | 2 / 3 / 4 | 6 / 9 / 13 | Cure 4% / 6% / 9%, mana 30 / 45 / 65, velocità 5% / 6% / 7% |

**Spell delle armi.** Lancio "rapido" vale 0,2 secondi, "normale" 0,35, "pesante"
0,5, "lento" 1. Le distanze sono in caselle.

| Spell e `key` | Lancio e mira | Mana | Ricarica | Effetto |
|---|---|---|---|---|
| Affondo `thrust` | Rapido, un nemico a 2,5 | 0 | 1,2 | 95 fisici, Ferita aperta |
| Fendente `slash` | Rapido, cono 2,5 di 90° | 0 | 1,2 | 85 fisici |
| Fendente verticale `cleave` | Normale, linea 4 x 1,2 | 15 | 10 | 215 fisici, stun 1,5 s |
| Turbine `whirlwind` | Istantanea, canalizzata 1,5 s, non interrompibile, avanza di 5 | 30 | 14 | 3 colpi da 100 fisici, cerchio 2,5 |
| Lama furiosa `furious_blade` | Istantanea, su di sé | 35 | 25 | Danni +50%, attacco +50% per 8 s |
| Freccia perforante `piercing_arrow` | Rapido, proiettile a 8,5 | 0 | 1,2 | 65 fisici, Difesa spezzata: difese -50% e danni subiti +15% per 5 s |
| Tripla freccia `triple_arrow` | Rapido, 3 proiettili a 7, ventaglio di 40° | 0 | 1,2 | 80 fisici, velocità -30% per 2 s |
| Freccia del cielo `sky_arrow` | Normale, a terra entro 8, cade dopo 0,6 s | 20 | 12 | 200 fisici, stun 1,2 s, cerchio 1,5 |
| Frecce esplosive `explosive_arrows` | Istantanea, su di sé | 25 | 20 | 6 s: frecce +20%, esplosione del 60% entro 3 |
| Mano veloce `quick_hand` | Istantanea, su di sé | 20 | 18 | Velocità di attacco +100% per 5 s |
| Pioggia di frecce `arrow_rain` | Normale, a terra entro 8 | 40 | 25 | 6 colpi da 125 fisici ogni 0,4 s, cerchio 3 |
| Palla di fuoco `fireball` | Rapido, proiettile a 9 | 0 | 1,2 | 60 magici, Bruciatura |
| Pozza di fuoco `fire_pool` | Rapido, a terra entro 8 | 0 | 4 | 4 colpi da 40 magici ogni 0,7 s, Bruciatura, cerchio 1,8 |
| Muro di fuoco `fire_wall` | Normale, a terra entro 7 | 35 | 18 | 5 s, largo 5: respinge di 1, Bruciatura |
| Lingua di fuoco `fire_tongue` | Istantanea, canalizzata 2,5 s, passo -40%, cono 5 di 50° | 30 | 12 | 10 colpi da 30 magici, Bruciatura |
| Meteorite `meteor` | Lento, a terra entro 10, cade dopo 0,8 s | 45 | 28 | 750 magici, Bruciatura da 15 al secondo, cerchio 3 |
| Tocco di luce `holy_touch` | Rapido, un alleato a 8 | 4 | 1,2 | Cura 24 |
| Luce `light` | Rapido, un nemico a 7 | 0 | 1,2 | 75 magici, cura 10 all'alleato ferito più vicino entro 5 |
| Cerchio sacro `holy_circle` | Normale, a terra entro 7 | 35 | 14 | 6 cure da 30 ogni secondo, cure ricevute +20%, cerchio 3 |
| Scudo sacro `holy_shield` | Rapido, un alleato a 8 | 25 | 10 | Scudo da 130 per 6 s |
| Miracolo `miracle` | Lento, attorno a sé entro 7 | 60 | 35 | Cura 250 e toglie i debuff |
| Colpo pesante `heavy_blow` | Rapido, un nemico a 2,5 | 0 | 1,2 | 60 fisici, danni -15% e velocità -25% per 2,5 s |
| Onda d'urto `shockwave` | Rapido, cono 3,5 di 80° | 0 | 4 | 75 fisici, spinge di 2 |
| Catena `chain` | Normale, proiettile a 8 | 25 | 14 | 120 fisici, tira fino davanti a te, Difesa spezzata |
| Pestone `stomp` | Normale, attorno a sé entro 3,5 | 25 | 14 | 130 fisici, root 2 s |
| Terremoto `earthquake` | Pesante, attorno a sé entro 5 | 50 | 35 | 320 fisici, stun 1,8 s |

*   Tocco di luce è l'unica Q che costa mana. Gratis, un guaritore annullerebbe da
    solo e per sempre i danni di un avversario.
*   Onda d'urto e Pozza di fuoco hanno 4 secondi di ricarica: ogni 1,2 secondi
    terrebbero un avversario lontano per sempre, o coprirebbero il terreno di fuoco.
*   Luce è la prima spell con `impl Action`: i dati non sanno dire "l'alleato ferito
    più vicino al bersaglio".
*   La Lancia tiene Scaglie, e usa Artiglio e Soffio di fuoco come il drago. Il
    Soffio applica Bruciatura al posto di Ustione, che sparisce.

**Spell di elmi, armature e scarpe**

Le altre armi, le altre spell da scegliere e l'elenco di ogni pezzo sono in
[arsenal.md](arsenal.md).

| Spell e `key` | Mana | Ricarica | Effetto |
|---|---|---|---|
| Scudo arcano `arcane_shield` | 0 | 25 | Scudo da 90 per 4 s, 40 mana |
| Provocazione `taunt` | 15 | 18 | I nemici del mondo entro 6 attaccano te per 3 s |
| Ruggito `battle_roar` | 25 | 25 | Entro 4: toglie i buff, silence 1,5 s |
| Grido di guerra `war_cry` | 20 | 25 | Danni +25% per 6 s |
| Purificazione `purify` | 20 | 20 | Toglie i tuoi debuff, e per 1,5 s sei immune a stun, root, silence e spinte |
| Purezza `purity` | 30 | 25 | Toglie i debuff agli alleati entro 6 |
| Ispirazione `inspiration` | 0 | 40 | 50 mana a te e agli alleati entro 6 |
| Cerchio di protezione `protection_circle` | 30 | 28 | A terra entro 5, cerchio 3, 5 s: difese +40%, niente spinte |
| Pelle di pietra `stone_skin` | 20 | 25 | Danni subiti -40% per 4 s |
| Spine `spikes` | 20 | 25 | Restituisce il 30% dei danni subiti per 5 s |
| Sete di sangue `bloodthirst` | 25 | 28 | Recuperi il 20% dei danni fatti per 6 s |
| Adrenalina `adrenaline` | 20 | 22 | Velocità di attacco +60% per 6 s |
| Rigenerazione `regeneration` | 25 | 25 | 5 cure da 25 a te e agli alleati entro 5 |
| Barriera `barrier` | 30 | 28 | Scudo da 80 per 5 s a te e agli alleati entro 5 |
| Scatto `sprint` | 10 | 15 | Velocità +60% per 3 s |
| Carica `charge` | 20 | 14 | Corri di 5: 70 fisici e root 1 s al primo nemico, Pietra per 2 s a te |
| Passo pesante `heavy_step` | 15 | 20 | Immune a rallentamenti e spinte per 5 s |
| Capriola `dodge` | 10 | 10 | Scatto di 3,5 in una direzione |
| Campo di gelo `frost_field` | 20 | 18 | Velocità -40% per 3 s entro 3 |
| Passo di luce `light_step` | 20 | 16 | Ti sposti all'istante fino a 4 |
| Scia `tailwind` | 20 | 22 | Velocità +40% per 3 s a te e agli alleati entro 6 |
| Aura opprimente `daunting_aura` | 5 al secondo | 25 | Interruttore 6 s, entro 3,5: i nemici fanno -50% di danni |
| Terreno consacrato `hallowed_ground` | 25 | 30 | Cerchio 3,5 che resta dov'eri, 6 s: difese +50% |
| Falange `phalanx` | 25 | 30 | Canalizzata 5 s, entro 3,5: difese +30%, fino a 3 volte |
| Santuario runico `runic_sanctuary` | 30 | 20 | A terra entro 7, cerchio 3, 5 s, 10 alleati: niente stun né spinte, difese +10% |
| Blocco di ghiaccio `ice_block` | 20 | 45 | Canalizzata 4 s: immune a tutto, fermo |

*   Sono tutte istantanee.
*   I danni restituiti da Spine non fanno scattare altre Spine né Sete di sangue,
    altrimenti due persone si colpirebbero all'infinito.

### File da cambiare

#### Schede e attributi

| File | Che cosa cambia e perché |
|---|---|
| `crates/macros/src/lib.rs` | Campi nuovi di `#[spell]`, `#[item]`, `#[buff]`, `#[debuff]`, `#[enemy]`. `like` copia da un'altra scheda. `spells` accetta gruppi. Le key accettano le cifre, per `sword_2` |
| `crates/content/build.rs` | Trova gli `impl Action` e collega ognuno alla sua spell. Segnala un `impl Action` senza `note` |
| `crates/content/src/lib.rs` | Espone i moduli nuovi. L'impronta delle schede comprende i campi nuovi |
| `crates/content/src/prelude.rs` | Funzioni nuove per effetti, forme e consegna. I nomi degli stati diventano valori che accettano `dealing`, `lasting` e simili |
| `crates/content/src/definition/mod.rs` | Dichiara i moduli nuovi |
| `crates/content/src/definition/spell.rs` | Campi nuovi di `SpellDef`, tipi `School`, `Delivery`, `Walk`, `Motion`, forma `Wall`, effetti nuovi, controlli in compilazione |
| `crates/content/src/definition/status.rs` | Campi nuovi di `StatusDef`, elenco `Control` (Stun, Root, Silence, Slow, Shove, Taunt), valori cambiati da una spell |
| `crates/content/src/definition/item.rs` | Statistiche, `tier`, `like`, `attack`, gruppi di spell al posto di `ItemSpells` |
| `crates/content/src/definition/actor.rs` | Statistiche complete, `attack`, `immune_to` |
| `crates/content/src/definition/stats.rs` **(nuovo)** | I dieci valori, usati da personaggi e oggetti, con somma e percentuali |
| `crates/content/src/definition/attack.rs` **(nuovo)** | Danno, tipo, ritmo e gittata dell'attacco automatico, con `melee` e `ranged` |
| `crates/content/src/definition/action.rs` **(nuovo)** | Il trait `Action` e l'elenco delle funzioni che può usare. Sta qui perché `content` non può dipendere da `rules` |
| `crates/content/src/definition/describe.rs` | Testo per tutti i campi nuovi, `note` compresa, e per gli stati con i valori veri |

#### Contenuti

| File | Che cosa cambia e perché |
|---|---|
| `crates/content/src/statuses/buffs.rs`, `debuffs.rs` | Effetti nuovi delle tabelle. Ustione sparisce, sostituita da Bruciatura |
| `crates/content/src/spells/mod.rs` | Dichiara `fire_staff`, `mace`, `helmet`, `shoes` |
| `crates/content/src/spells/sword/` | Nuovi `thrust.rs`, `cleave.rs`, `furious_blade.rs`. Cambiano `slash.rs`, `whirlwind.rs`, `mod.rs`. `stunning_blow.rs` va in `enemies/` |
| `crates/content/src/spells/bow/` | Nuovi `triple_arrow.rs`, `sky_arrow.rs`, `explosive_arrows.rs`, `quick_hand.rs`. Cambiano `piercing_arrow.rs`, `arrow_rain.rs`, `mod.rs`. `arrow.rs` va in `enemies/` |
| `crates/content/src/spells/fire_staff/` **(nuovo)** | `mod.rs`, `fireball.rs`, `fire_pool.rs`, `fire_wall.rs`, `fire_tongue.rs`, `meteor.rs` |
| `crates/content/src/spells/holy_staff/` | Nuovi `holy_touch.rs`, `holy_shield.rs`, `miracle.rs`. Cambiano `light.rs`, `holy_circle.rs`, `mod.rs`. `heal.rs` va in `enemies/` |
| `crates/content/src/spells/mace/` **(nuovo)** | `mod.rs`, `heavy_blow.rs`, `shockwave.rs`, `chain.rs`, `stomp.rs`, `earthquake.rs` |
| `crates/content/src/spells/helmet/` **(nuovo)** | `mod.rs`, `arcane_shield.rs`, `taunt.rs`, `battle_roar.rs`, `purity.rs`, `inspiration.rs`. Da `armor/` arrivano `war_cry.rs` e `purify.rs` |
| `crates/content/src/spells/armor/` | Nuovi `protection_circle.rs`, `spikes.rs`, `bloodthirst.rs`, `adrenaline.rs`, `barrier.rs`. Cambiano `stone_skin.rs`, `regeneration.rs`, `mod.rs` |
| `crates/content/src/spells/shoes/` **(nuovo)** | `mod.rs`, `charge.rs`, `heavy_step.rs`, `dodge.rs`, `light_step.rs`, `tailwind.rs`. Da `armor/` arrivano `sprint.rs` e `frost_field.rs` |
| `crates/content/src/spells/enemies/` | Cambiano `curse.rs` e `mod.rs`. Arrivano `stunning_blow.rs`, `arrow.rs`, `heal.rs` |
| `crates/content/src/spells/dragon/` | Tutte e sei le spell, più l'elenco: `claw.rs`, `fire_breath.rs`, `meteor_rain.rs`, `roar.rs`, `scales.rs`, `tail_sweep.rs`, `mod.rs`. Servono `school` e `mana` |
| `crates/content/src/items/mod.rs` | Gli elenchi `PLATE` e `PIECES` tengono solo il tier 1. Che cosa danno cassa e nemici oltre a questo è nel lavoro sul crafting |
| `crates/content/src/items/weapons/` | Nuovi `fire_staff.rs`, `mace.rs`. Ogni file contiene i tre tier: `sword.rs`, `bow.rs`, `holy_staff.rs`, `dragon_spear.rs`. Cambia `mod.rs` |
| `crates/content/src/items/helmets/`, `armors/`, `shoes/` | Nuovi `cloth_hood.rs`, `cloth_robe.rs`, `cloth_sandals.rs`. Tre tier e nuove spell nei sei file esistenti. Cambiano i tre `mod.rs` |
| `crates/content/src/actors/` | Valori della tabella in `player.rs`, `goblin.rs`, `archer.rs`, `shaman.rs`, `dragon.rs` |
| `crates/content/tests/published.rs` | Oggetti nuovi nell'elenco. L'ordine delle spell può cambiare, le loro key no, perché ora sono salvate. Controlla che i tier siano coerenti |

#### Regole

| File | Che cosa cambia e perché |
|---|---|
| `crates/rules/src/lib.rs`, `config.rs` | Costanti di resistenza al controllo, Focus Fire ed Escalation. Spariscono `STUN_IMMUNITY`, `MANA_IN_COMBAT` e `HEALTH_PER_SECOND`, ora statistiche |
| `crates/rules/src/combat/mod.rs` | Dichiara e ordina i sistemi nuovi |
| `crates/rules/src/combat/stats.rs` **(nuovo)** | Calcola le statistiche da base, oggetti ed effetti. Restituisce anche le voci separate per la finestra **i** |
| `crates/rules/src/combat/damage.rs` | Formula con difese, scudi, Focus Fire ed Escalation. `Power` sparisce |
| `crates/rules/src/combat/status.rs` | Livelli, effetti nel tempo, immunità, scudi, purificazione e dissoluzione, valori cambiati dalle spell |
| `crates/rules/src/combat/control.rs` **(nuovo)** | Resistenza al controllo e immunità. Dice se un personaggio può camminare, lanciare, scattare o attaccare |
| `crates/rules/src/combat/crowd.rs` **(nuovo)** | Conta gli avversari per Focus Fire e i bersagli per Escalation |
| `crates/rules/src/combat/shove.rs` **(nuovo)** | Spinte, trazioni, scatti e teletrasporto, fermati dagli ostacoli |
| `crates/rules/src/combat/projectile.rs` **(nuovo)** | Movimento e urti dei proiettili, ventaglio compreso |
| `crates/rules/src/combat/attack.rs` **(nuovo)** | Attacco automatico per tutti i personaggi |
| `crates/rules/src/combat/effects.rs` **(nuovo)** | Applica gli effetti a un bersaglio. Esce da `run.rs`, perché ora serve anche a proiettili, attacchi ed effetti nel tempo |
| `crates/rules/src/combat/action.rs` **(nuovo)** | Realizza le funzioni disponibili negli `impl Action` |
| `crates/rules/src/combat/cast/mod.rs` | Dati della canalizzazione e motivi di rifiuto. `CombatEvent` dice anche scudi, spostamenti e fine dei proiettili |
| `crates/rules/src/combat/cast/start.rs` | Silenzio, mana salvo se interrotto, `stand`, movimento durante il lancio |
| `crates/rules/src/combat/cast/run.rs` | Canalizzazione e sua interruzione, muro, frecce esplosive. Usa `effects.rs` |
| `crates/rules/src/combat/shapes.rs` | Forma del muro, usata da colpi e avvisi a terra |
| `crates/rules/src/combat/mana.rs` | Massimo e rigenerazione dalle statistiche, mana dei nemici |
| `crates/rules/src/combat/fight.rs` | Vita che torna secondo la statistica. Gli effetti nel tempo tengono in combattimento |
| `crates/rules/src/actors/mod.rs` | `Actor` porta statistiche, mana, attacco e immunità |
| `crates/rules/src/actors/movement.rs` | Radici, passo durante lancio e canalizzazione, precedenza alle spinte |
| `crates/rules/src/actors/ai.rs` | Mana, proiettili, scudi e spell di movimento nella scelta |
| `crates/rules/src/actors/enemies.rs` | Attacco automatico, provocazione, mana pieno al ritorno al campo |
| `crates/rules/src/actors/dragon.rs` | Attacco automatico nelle pause, immunità, mana pieno quando lo scontro ricomincia |
| `crates/rules/src/actors/player/mod.rs` | Statistiche alla nascita. `ChooseSpell` indica anche il gruppo |
| `crates/rules/src/actors/player/commands.rs` | Nuovo `ChooseSpell`, controlli di silenzio e radici |
| `crates/rules/src/actors/player/orders.rs` | `Attack` usa l'attacco automatico e non più la Q |
| `crates/rules/src/actors/player/queue.rs` | Non mette in coda ciò che un controllo impedisce |
| `crates/rules/src/actors/player/respawn.rs`, `crates/rules/src/battle/people.rs` | Vita e mana pieni secondo le statistiche. Contatori di controllo azzerati |
| `crates/rules/src/items/inventory.rs` | Una scelta per gruppo, salvata per nome. Statistiche dagli oggetti |
| `crates/rules/src/items/mod.rs` | Esportazioni al posto di `ItemSpells` |
| `crates/rules/src/net.rs` | Statistiche al proprietario, scudi e livelli a chi è vicino, numero di protocollo nuovo |

#### Salvataggi e server

| File | Che cosa cambia e perché |
|---|---|
| `crates/server/migrations/` **(nuovo)** | `NNNN_item_spells.sql`, con il primo numero libero. Sostituisce `items.choice` con `items.spells text[]`, traducendo le scelte esistenti con l'ordine attuale |
| `crates/server/src/storage.rs` | Legge e scrive i nomi delle spell. Un nome che non è più nell'oggetto vale la prima del gruppo |
| `crates/server/tests/storage.rs` | Scelte di Q e W che tornano dopo un salvataggio. Migrazione provata con dati vecchi |

#### Client

| File | Che cosa cambia e perché |
|---|---|
| `crates/client/src/input.rs` | Spazio, uno o due clic, avvisi per silenzio, radici e mana |
| `crates/client/src/settings.rs`, `ui/settings.rs` | Scelta tra un clic e due clic per attaccare, salvata |
| `crates/client/src/selection.rs` | Spazio senza selezione prende il nemico più vicino al mouse |
| `crates/client/src/online.rs` | Ricostruisce proiettili e canalizzazioni dai dati del server |
| `crates/client/src/ui/mod.rs` | Dichiara i moduli nuovi |
| `crates/client/src/ui/statuses.rs` **(nuovo)** | Fila di icone e riquadro con i dettagli, usata da badge e drago |
| `crates/client/src/ui/stats.rs` **(nuovo)** | Finestra delle statistiche con la provenienza di ogni valore |
| `crates/client/src/ui/item_card.rs` **(nuovo)** | Scheda dell'oggetto, disegnabile anche dagli artigiani |
| `crates/client/src/ui/badges.rs` | Fila di icone sotto i due badge, scudo sulla barra, mana dei nemici |
| `crates/client/src/ui/hud/layout.rs`, `mod.rs`, `update.rs` | Via le scritte degli effetti, icone sotto il drago, tasti spenti dal controllo |
| `crates/client/src/ui/inventory/mod.rs`, `view.rs`, `hands.rs` | Icona **i**, tier e scheda nuova. `view.rs` cede la scheda a `item_card.rs` |
| `crates/client/src/render/atlas.rs` | Icona di ogni stato |
| `crates/client/src/render/frames.rs` | Generato da `tools/atlas`, non si scrive a mano |
| `crates/client/src/render/effects/` | `spells.rs`: proiettili, muro, pozza, canalizzazione. `numbers.rs`: colori di fisico e magico, scudo. `motion.rs`: scatti e spinte. `mod.rs`, `stage.rs`, `tests.rs` di conseguenza |
| `crates/client/src/render/signals/` | `warnings.rs` e `rows.rs`: muro, proiettili e ventaglio. `mod.rs`: barra della canalizzazione. `tests.rs` di conseguenza |
| `crates/client/src/render/sprites/` | `attached.rs`: segni di radici e silenzio. `animate.rs`, `clips.rs`: attacco, scatto, canalizzazione. `items.rs`, `dress.rs`: armi nuove e tier. `tests.rs` di conseguenza |
| `crates/client/src/audio/mod.rs`, `hear.rs` | Suono di ogni spell nuova, dell'attacco e dello scudo |

#### Grafica, suoni, prove e documenti

| File | Che cosa cambia e perché |
|---|---|
| `tools/atlas/src/icons.rs` | Icone di spell, stati e oggetti nei tre tier |
| `tools/atlas/src/characters.rs` | Bastone di fuoco, Mazza e tier delle armi in mano |
| `tools/atlas/src/effects.rs`, `palette.rs`, `main.rs` | Effetti nuovi, colori dei tier, elenco degli stati |
| `apps/client/assets/atlas/characters.png`, `effects.png` | Generati da `tools/atlas` |
| `tools/sounds/src/effects.rs`, `main.rs`, `apps/client/assets/sounds/` | Suoni nuovi, generati: bruciatura, scudo, catena, scossa, silenzio |
| `art/prompts.md` | Descrizione dei disegni nuovi |
| `crates/rules/tests/` | Nuovi `control.rs`, `attack.rs`, `projectiles.rs`, `stats.rs`, `crowd.rs`. Si aggiornano `common/mod.rs`, `spells.rs`, `status.rs`, `mana.rs`, `dragon.rs`, `fight.rs`, `inventory.rs`, `party.rs`, `battle.rs`, `world.rs` |
| `crates/client/tests/interface.rs` | Finestra **i**, icone e riquadro, uno e due clic, Spazio, tasti spenti |
| `crates/client/tests/online/` | `main.rs`: proiettili e canalizzazioni uguali su due schermi. `saves.rs`: scelte che tornano. `crowd.rs`: tempo del server con 20 persone |
| `apps/client/examples/snapshot.rs`, `benchmark.rs`, `trailer.rs` | Scene con armi, icone e finestre nuove. Misura dei fotogrammi |
| `README.md` | Tasti e regole nuove |
| `docs/designs/content.md` | Campi nuovi e limiti superati |
| `docs/designs/drago.md`, `multiplayer.md` | Rimandano a questo documento dove le regole cambiano |

### Punti da non sbagliare

*   **Ordine in un passo del server:** effetti nel tempo, controllo, lanci,
    canalizzazioni, proiettili, attacchi automatici, spostamenti, morti. Lo stesso
    ordine sempre, o i test non sono ripetibili.
*   **Client e server insieme.** Un client vecchio non può entrare in un server
    nuovo. Vanno pubblicati nello stesso momento.
*   **Copia del database prima della migrazione.** Un server vecchio non legge i dati
    nuovi, quindi per tornare indietro serve quella copia.
*   **Unione con gli altri lavori.** Il crafting tocca `ItemDef`, `inventory.rs`,
    `published.rs`, `run.rs` e il database. Le alture toccano movimento e mappa. Chi
    entra in `main` per secondo adatta il proprio lavoro.

### Come si controlla

*   Ogni riga delle tabelle ha un test: danno, durata, ricarica e mana.
*   Ogni CUJ di questo documento ha un test di regole o di interfaccia.
*   La durata dello scontro con il drago si misura in simulazione con ogni arma.
*   Il limite di 4 secondi di blocco ogni 10 si prova con dieci mazze su un solo
    bersaglio.
*   Il doppio danno massimo delle frecce esplosive si prova su un bersaglio solo.
*   Tempo del server con 20 persone e fotogrammi al secondo si misurano alla fine di
    ogni fase.

### Ordine dei lavori (scelta: A, con più agenti in parallelo)

L'autore ha scelto di completare prima il motore e poi tutto il resto, dividendo il
lavoro tra più agenti.

| Fase | Lavori in parallelo | Che cosa si prova alla fine |
|---|---|---|
| **0. Fondamenta** | Nessuno: le fa un agente solo. Tipi delle schede, statistiche, `effects.rs`, firme dei moduli nuovi | Il gioco di oggi, con le stesse spell |
| **1. Motore** | **1a** stati, resistenza al controllo, Focus Fire ed Escalation. **1b** lancio, canalizzazione, `Action`. **1c** proiettili, spostamenti, muro. **1d** attacco automatico, Spazio e clic | Spell di prova per ogni caratteristica, nei test |
| **2. Interfaccia e salvataggi** | **2a** icone degli stati e finestra **i**. **2b** scheda dell'oggetto, scelte Q e W, database. **2c** disegno di proiettili, muro, canalizzazione | Tutto il motore visibile e giocabile con le armi attuali |
| **3. Armi** | **3a** spada e arco. **3b** bastone di fuoco. **3c** bastone sacro. **3d** mazza | Le armi nuove, tier 1 |
| **4. Equipaggiamento** | **4a** elmi. **4b** armature. **4c** scarpe. **4d** tier 2 e 3 | I tre ruoli completi |
| **5. Nemici e bilanciamento** | **5a** nemici e drago. **5b** misure, scene, documenti | Il gioco completo, con i limiti misurati |

Regole per lavorare in parallelo:

*   La fase 0 non si divide. Se ognuno inventasse i propri tipi, i pezzi non si
    unirebbero.
*   Ogni agente ha la propria copia del progetto, il proprio ramo e il proprio elenco
    di file. Se deve toccarne uno di un altro, lo chiede al coordinatore.
*   `icons.rs`, `effects.rs` di `tools/atlas`, `audio/mod.rs` e `published.rs` servono
    a molti. Ognuno aggiunge solo le proprie righe. Immagini, suoni e `frames.rs`
    generati li rifà soltanto il coordinatore, dopo l'unione.
*   Al massimo quattro agenti insieme: compilano tutti sullo stesso computer.
*   Una fase comincia solo quando il codice della precedente è unito.
*   Prima si scrive tutto il codice, test compresi. Compilazione, test e `clippy` si
    eseguono alla fine, per scelta dell'autore. Il prezzo è che gli errori si
    scoprono tutti insieme. Per questo la fase 0 scrive anche le firme dei moduli, e
    chi lavora in parallelo le usa senza cambiarle.

Gli ordini confrontati:

| Ordine | Fasi successive | Vantaggi | Quando non funziona |
|---|---|---|---|
| **A. Prima tutto il motore** | 1 motore completo e attacco automatico, 2 armi, 3 vestiti, 4 tier, 5 nemici e drago | Ogni parte del motore si scrive una volta sola | La prima arma nuova si gioca tardi. Un errore nel motore si scopre solo allora |
| **B. Un'arma alla volta** | 1 attacco automatico e spada, 2 arco, 3 bastone di fuoco, 4 mazza, 5 bastone sacro, 6 vestiti, 7 tier, 8 nemici e drago | Qualcosa di nuovo da provare a ogni fase. Il motore cresce solo di ciò che serve | Il motore si riapre più volte. Tra una fase e l'altra le armi non sono equilibrate |
| **C. Un ruolo alla volta** | 1 attacco automatico e danni: spada, arco, bastone di fuoco, cuoio. 2 tank: mazza, piastre. 3 guaritore: bastone sacro, stoffa. 4 tier, 5 nemici e drago | Ogni ruolo si prova intero | La prima fase è la più grande. Fino alla terza il gioco di gruppo è incompleto |
