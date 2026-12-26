# Città iniziale, crafting e raccolta

*   **Author:** Alessandro Bruno
*   **Status:** In corso
*   **Date:** 2026-12-25

--------------------------------------------------------------------------------

## Overview

Chi inizia a giocare compare in una città abitata da personaggi amichevoli (NPC).
Due di loro sono artigiani e aprono lo stesso menu, con la lista degli oggetti che
si possono creare:

*   **L'artigiano gratuito** crea qualsiasi oggetto della lista senza chiedere
    nulla. Serve a provare subito armi, armature e attrezzi. Dà anche le
    [cavalcature](mounts.md), che non hanno una ricetta e che l'altro non offre.
*   **L'artigiano normale** chiede i materiali della ricetta e li consuma.

Un terzo abitante, **Caronte**, porta subito dentro un dungeon a scelta. Serve solo per
provarli: vedi [dungeon.md](dungeon.md).

Altri tre abitanti aprono i [mercati](mercato.md), dove i giocatori comprano e vendono tra
loro: **Ezio** al centro e **Livia** vicino alla porta sud aprono il Mercato, **Corvo**, a
ovest, il Mercato nero.

Vicino alla porta est **Tullio**, lo stalliere, vende cavalli a 200 Gold: chi muore perde
anche il proprio. Vedi [loot.md](loot.md).

I materiali si raccolgono da alberi e massi lungo la strada. Ognuno ha un numero
limitato di pezzi. Alcuni oggetti, gli attrezzi, fanno raccogliere più in fretta un
determinato materiale.

Materiali e oggetti hanno tre livelli, i **tier** 1, 2 e 3. Con i materiali del tier 3
si crea la versione di tier 3 dello stesso oggetto: stesse spell, valori più alti,
aspetto diverso.

Un secondo progetto, il [documento del combattimento](combattimento.md), decide quali
armi e vestiti esistono e quanto valgono a ogni tier. È stato realizzato per primo. Ciò
che questo documento prende da lì è scritto in
[Che cosa arriva dal combattimento](#che-cosa-arriva-dal-combattimento). Nel frattempo
sono arrivate anche le [alture](heights.md) e le [cavalcature](mounts.md).

Due parole usate in tutto il documento:

*   La **definizione** è il testo nel codice che descrive un oggetto. Si scrive con gli
    attributi spiegati in [content.md](content.md), come `#[item]`.
*   La **scheda** è il riquadro sullo schermo con le informazioni di un oggetto.

## The Problem

Oggi il gioco offre solo combattimento, e gli oggetti si ottengono in due modi:
con la fortuna, dai nemici piccoli, o dalla cassa del drago.

1.  **Non si può puntare a un oggetto.** Chi vuole un elmo di piastre può solo
    uccidere nemici e sperare.
2.  **Il mondo è uno sfondo.** Alberi e massi bloccano il passo ma non servono a
    niente. Tra la partenza e il drago c'è un solo motivo per fermarsi: combattere.
3.  **La partenza è vuota.** Si compare in una radura, senza nessuno e senza
    indicazioni su cosa fare.
4.  **Provare un oggetto è lento.** Per vedere in gioco un'arma appena aggiunta
    bisogna trovarla, oppure cambiare il codice dell'equipaggiamento iniziale.

I primi tre riguardano chi gioca, il quarto chi sviluppa il gioco. Per questo gli
artigiani sono due.

## Goals

### Città e NPC

*   La partenza si trova in una città riconoscibile a colpo d'occhio, con almeno due
    artigiani.
*   La città è una zona sicura: lì nessuno può ferire o essere ferito, e i nemici non
    entrano. Il confine si vede a terra e un avviso dice quando lo si attraversa.
*   Gli NPC sono amichevoli: non attaccano, non si possono attaccare e non vengono
    scelti come bersaglio da una spell. Hanno il nome sopra la testa.
*   Cliccando un artigiano il personaggio gli si avvicina e, quando è abbastanza
    vicino, si apre il menu. Se ci si allontana il menu si chiude.
*   Si capisce quale dei due artigiani è gratuito prima di aprire il menu.
*   Vicino al centro c'è il [Deposito](deposito.md), una cassa dove ognuno tiene al
    sicuro i propri oggetti.

### Crafting

*   Il menu mostra la lista degli oggetti creabili. Cliccandone uno si vede la sua
    scheda: statistiche, spell, ricetta e pulsante "Crea".
*   Nella scheda si sceglie il tier 1, 2 o 3. Cambiano le statistiche mostrate e i
    materiali richiesti, che sono dello stesso tier. Se di un oggetto esiste un tier
    solo, si vede solo quello.
*   Per ogni materiale la scheda dice quanti ne servono e quanti se ne hanno. Se ne
    mancano, dall'artigiano normale il pulsante è spento.
*   Dall'artigiano gratuito la ricetta resta visibile, ma non viene consumato nulla.
*   La creazione è immediata. Se l'oggetto non entra nella borsa, un avviso lo dice
    e i materiali restano al giocatore.
*   Anche la Lancia del drago si può creare, ma dall'artigiano normale servono le
    scaglie, che si trovano solo nella cassa del drago.
*   La scheda di un oggetto creato dice "Creato da" e il nome di chi l'ha creato. Il
    nome resta lo stesso anche quando l'oggetto passa a un'altra persona.
*   La ricetta si scrive nella definizione dell'oggetto, con materiali e quantità. Una ricetta
    sbagliata, per esempio con un oggetto che non esiste o con quantità zero, ferma
    la compilazione con un messaggio chiaro.
*   Trascinando un oggetto fuori dalla finestra dell'inventario il gioco chiede se
    distruggerlo, con "Sì" e "No". Così la borsa si può sempre svuotare.

### Raccolta

*   Si raccolgono tre materiali: legno dagli alberi, pietra dai massi e metallo dai
    massi con una vena. Ognuno esiste in tre tier, con colore e forma diversi sia nel mondo sia
    nella borsa.
*   Alcuni alberi giganti fanno solo da paesaggio e non si possono tagliare. Si
    distinguono a colpo d'occhio da quelli normali.
*   Cliccando un punto di raccolta il personaggio ci va e comincia da solo. Sopra
    compare una barra con i pezzi rimasti, per esempio "3/5".
*   Ogni pezzo entra nella borsa appena raccolto. Camminare o lanciare una spell
    interrompe la raccolta e non fa perdere i pezzi già presi.
*   I pezzi di un punto sono di tutti: se un giocatore ne prende due, anche gli altri
    vedono "3/5".
*   Un punto esaurito si vede che è esaurito, e dopo un certo tempo si riempie di
    nuovo. Vicino alla città il tempo è più breve.
*   I pezzi dello stesso materiale e tier si sommano in un solo posto della borsa, fino
    a 99.

### Attrezzi

*   Esiste almeno un attrezzo per ogni materiale. Raccoglie più in fretta solo il
    suo materiale, e la scheda dice di quanto.
*   L'attrezzo si indossa in un posto tutto suo, accanto ad arma, elmo, armatura,
    scarpe e cavalcatura. L'arma resta in mano. Se ne indossa uno alla volta, e nella
    borsa non ha effetto.
*   I materiali di tier 1 si raccolgono anche senza attrezzo, più lentamente:
    altrimenti nessuno potrebbe procurarsi i materiali per il primo.
*   Quelli di tier 2 chiedono l'attrezzo giusto almeno di tier 1, quelli di tier 3
    almeno di tier 2. Senza, il personaggio non parte e un avviso dice che cosa serve.
*   Gli attrezzi si creano dagli artigiani come gli altri oggetti.

### Online

*   Raccolta e creazione le decide il server. Un programma modificato non può
    ottenere pezzi più in fretta o da lontano, né oggetti dall'artigiano normale senza
    pagarne i materiali.
*   Tutto funziona anche in solitaria, con le stesse regole.
*   I due artigiani ci sono ovunque, anche sul server pubblico.
*   I personaggi già salvati entrano senza perdere oggetti e non si risvegliano
    dentro un muro.

### Limiti misurabili

*   Da "Play" al primo oggetto creato dall'artigiano normale passano meno di 5
    minuti.
*   Restano validi i limiti del gioco: 60 fotogrammi al secondo a 1920x1080 sul Mac
    M1 e meno di 500 MB di RAM.

## Non-Goals

*   **Valuta e mercato.** Sono arrivati dopo, in [loot.md](loot.md) e
    [mercato.md](mercato.md). Qui si prepara solo la firma di chi ha creato un oggetto.
*   **Perdere gli oggetti alla morte.** Anche questo è in [loot.md](loot.md).
*   **Livelli di esperienza** nella raccolta o nella creazione. Conta solo
    l'attrezzo.
*   **Materiali lavorati in più passaggi**, come legno che diventa assi.
*   **Riparazioni e usura degli attrezzi.**
*   **Portare un oggetto da un tier al successivo.** Quello di tier 2 si crea da capo.
*   **Missioni e dialoghi.** Gli NPC aprono un menu e basta.
*   **Edifici in cui entrare** e città costruite dai giocatori.
*   **Raccolta di erbe, pelli e pesci.**

## Open Questions

Nessuna.

## Critical User Journeys (CUJs)

### CUJ 1: Provare un oggetto gratis

*   **Given**: un personaggio nuovo, appena comparso in città con posto nella borsa.
*   **When**: clicca l'artigiano gratuito, il personaggio si avvicina e il menu si apre.
    Sceglie "Elmo di piastre" nella lista e preme "Crea".
*   **Then**: l'elmo compare nella borsa e nessun materiale viene chiesto o consumato.

### CUJ 2: Raccogliere un materiale

*   **Given**: un personaggio vicino a un albero con 5 pezzi, senza attrezzi.
*   **When**: clicca l'albero e aspetta.
*   **Then**: la barra passa da "5/5" a "4/5" e così via, e a ogni passo il legno nella
    borsa aumenta di uno nello stesso posto. A zero la raccolta si ferma e l'albero
    appare esaurito. Più tardi è di nuovo pieno.

### CUJ 3: Creare un oggetto con i materiali

*   **Given**: un personaggio con meno materiali di quelli richiesti dall'elmo.
*   **When**: apre il menu dell'artigiano normale, trova il pulsante spento e legge i
    pezzi che mancano. Li raccoglie, torna e preme "Crea".
*   **Then**: i materiali della ricetta spariscono dalla borsa e compare l'elmo. La sua
    scheda dice "Creato da" e il nome del personaggio. Nella cassa del drago si può anche
    mettere un oggetto: se un'altra persona lo prende da lì, legge lo stesso nome.

### CUJ 4: Raccogliere più in fretta

*   **Given**: un personaggio che ha creato un'ascia e la indossa.
*   **When**: raccoglie prima da un albero e poi da un masso.
*   **Then**: l'albero si svuota più in fretta di quanto facesse a mani nude, il masso
    nello stesso tempo di prima.

### CUJ 5: Ciò che non deve riuscire

*   **Given**: un personaggio con la borsa piena, oppure lontano dall'artigiano, oppure
    senza materiali.
*   **When**: il suo programma chiede comunque al server di creare o raccogliere.
*   **Then**: il server rifiuta, la borsa non cambia e nessun materiale si perde. Se la
    borsa è piena, chi gioca vede un avviso.

### CUJ 6: Rifugiarsi in città

*   **Given**: un personaggio inseguito da un nemico e da un altro giocatore.
*   **When**: attraversa il confine della città.
*   **Then**: i colpi non gli tolgono più vita, il nemico torna indietro e anche lui non
    può più ferire nessuno. Appena esce torna attaccabile.

### CUJ 7: Rientrare con un personaggio già salvato

*   **Given**: un personaggio salvato prima di questa modifica, fermo dove ora c'è la
    città.
*   **When**: chi lo possiede rientra nel gioco aggiornato.
*   **Then**: ha tutti i suoi oggetti e si trova in un punto da cui può camminare.

### CUJ 8: Creare la Lancia del drago

*   **Given**: un personaggio che ha preso 5 scaglie dalla cassa del drago, con 8 metalli
    e 4 legni di tier 2.
*   **When**: dall'artigiano normale sceglie "Lancia del drago" e confronta i tier.
*   **Then**: al tier 2 il pulsante è acceso, al tier 1 e al 3 è spento perché mancano
    metallo e legno. Premendo "Crea" spariscono le scaglie e i materiali, e compare la
    Lancia di tier 2.

### CUJ 9: Svuotare la borsa

*   **Given**: un personaggio con la borsa piena e l'inventario aperto.
*   **When**: trascina un oggetto fuori dalla finestra, e il gioco chiede "Vuoi
    distruggere Elmo di piastre?".
*   **Then**: con "Sì" l'oggetto sparisce per sempre e il posto si libera. Con "No" resta
    dov'era.

## Technical Plan (Architecture)

Le regole stanno in `crates/rules` e valgono uguali per server e solitaria. Il
client chiede e disegna, il server decide. Le definizioni stanno in `crates/content`.

Il gioco ha già le **battaglie**: una modalità a squadre su un'isola separata, con una
base protetta per ogni squadra. In questo documento "battaglia" è sempre quella modalità.
Un combattimento qualsiasi nel mondo aperto si chiama "scontro".

```mermaid
flowchart LR
    A["Clic su artigiano o albero"] --> B["PlayerCommand"]
    B --> C["Server: Order, il personaggio cammina"]
    C --> D["AtCrafter: menu aperto"]
    C --> E["Gathering: raccolta in corso"]
    D --> F["Craft(oggetto): controlli e scambio"]
    E --> G["Un pezzo ogni tot secondi"]
    F --> H["Inventory"]
    G --> H
    H --> I["Client del proprietario"]
```

### Che cosa arriva dal combattimento

*   **Una definizione per ogni tier.** `PlateHelmet`, `PlateHelmet2` e `PlateHelmet3` sono
    tre oggetti distinti, con chiavi `plate_helmet`, `plate_helmet_2` e `plate_helmet_3`.
    Icone, figure in mano e salvataggi dipendono già solo dall'oggetto, quindi non cambiano
    e il database non ha bisogno di una colonna per il tier. Il costo è che ogni oggetto si
    scrive tre volte: per questo esiste `like`, che copia ciò che non cambia. L'alternativa
    era un oggetto solo con il tier salvato accanto, come la quantità. Ha deciso l'autore.
*   **I campi `tier` e `like`**, e le cifre nelle chiavi.
*   **I valori di armi e vestiti ai tier 2 e 3**, e gli oggetti nuovi di quel progetto.
*   **Le spell scelte.** Le spell di un oggetto sono divise in gruppi e il giocatore ne
    sceglie una per gruppo. La scelta resta nell'oggetto e passa di mano con lui.

Tutto questo c'era già quando questo lavoro è cominciato (vedi Ordine di lavoro).
Restavano da fare qui: oggetti che non si indossano o non hanno spell, quantità, firma,
ricette e il comando per distruggere un oggetto.

### Definizioni: materiali, attrezzi e ricette

Prima ogni oggetto aveva per forza un posto dove si indossa. Un pezzo di legno non ce
l'ha, quindi `ItemDef` distingue tre tipi:

| Attributo | Che cosa descrive | Campi propri |
|---|---|---|
| `#[item]` | Ciò che si indossa, come prima, cavalcature comprese | `slot`, `spells`, bonus |
| `#[material]` | Ciò che serve solo per creare | `source` (`Wood`, `Stone` o `Ore`) e `tier`, insieme; mancano entrambi se non si raccoglie. `needs_tool` è il tier minimo dell'attrezzo; se manca bastano le mani |
| `#[tool]` | Ciò che fa raccogliere più in fretta, e i materiali migliori | `gathers` (`Wood`, `Stone` o `Ore`) |

I tre attributi finiscono nello stesso elenco `ItemId`, come già fanno `#[buff]` e
`#[debuff]` con `StatusId`. Borsa, icone e salvataggi continuano a conoscere un solo
tipo di identificativo.

`#[item]` e `#[tool]` accettano in più la ricetta:

```rust
#[item(
    key = "plate_helmet",
    name = "Elmo di piastre",
    tier = 1,
    slot = Helmet,
    health = 150.0,
    physical_defence = 12.0,
    magic_defence = 8.0,
    spells = [Taunt, BattleRoar, ArcaneShield],
    recipe = [(Ore, 8), (Wood, 2)],
)]
pub struct PlateHelmet {}
```

*   I materiali che si raccolgono sono nove, uno per ogni coppia di origine e tier. La
    compilazione si ferma se una coppia manca o è ripetuta.
*   `needs_tool` è sempre più basso del tier del materiale, e la compilazione si ferma
    se non lo è. Un attrezzo si crea con materiali del suo stesso tier: se il legno di
    tier 2 chiedesse l'ascia di tier 2, nessuno potrebbe mai fare la prima.
*   Ogni tier ha la sua definizione, anche per gli attrezzi.
*   Le definizioni di tier 2 e 3 scrivono `like = PlateHelmet` e copiano da lì ciò che non
    cambia, ricetta compresa. `like` resta leggibile, perché il menu lo usa per riunire i
    tre tier sotto una voce sola.
*   La ricetta si scrive quindi una volta. `Wood` significa "legno dello stesso tier di
    questo oggetto": l'elmo di tier 3 chiede 8 metalli e 2 legni di tier 3.
*   Un ingrediente può essere anche un oggetto preciso, come la scaglia di drago. In
    questo caso resta lo stesso in tutti i tier.
*   Chi non ha `recipe` non compare nella lista degli artigiani. È il caso delle
    cavalcature, che non hanno nemmeno un tier.
*   Fermano la compilazione: un ingrediente che non esiste, una quantità zero, lo
    stesso ingrediente due volte, un oggetto che chiede se stesso, un materiale con una
    ricetta, più di quattro ingredienti (sullo schermo la scheda non ne contiene di più).
*   Le ricette entrano nell'impronta dei contenuti, quindi un client con ricette
    diverse viene rifiutato all'ingresso, come succede già per le spell.

### Scaglie e Lancia del drago

La cassa del drago dà un materiale nuovo, la **scaglia di drago**, che non si trova in
nessun altro posto. Prende il posto della Lancia già pronta: a ogni vittoria la cassa
contiene 5 scaglie, i due pezzi casuali di prima e, di rado, il cucciolo di Vharok. La
Lancia si ottiene solo creandola, ed entra nella lista degli artigiani:

```rust
recipe = [(DragonScale, 5), (Ore, 8), (Wood, 4)]
```

*   La scaglia non ha tier e non ha `source`: non si raccoglie da un punto della mappa.
    È la sola eccezione ai nove materiali. Nella ricetta si scrive con il suo nome.
*   Il tier della Lancia dipende quindi da metallo e legno. Le stesse 5 scaglie fanno
    una Lancia di tier 1 o di tier 3.
*   L'artigiano gratuito la crea senza scaglie, come ogni altro oggetto.
*   Le 5 scaglie sono un solo mucchio e la cassa è comune, come oggi: chi arriva prima
    le prende tutte. Una vittoria vale quindi una Lancia, per una persona sola.
*   Chi possiede già una Lancia la conserva.

### Borsa: quantità

`Item` acquista una quantità. Armi, vestiti e attrezzi valgono sempre 1. I materiali si
sommano fino a 99 per ogni posto della borsa, poi se ne occupa un altro.

*   Raccogliere cerca prima un mucchio non pieno dello stesso materiale, poi un posto
    libero.
*   Trascinare un mucchio su uno uguale li unisce. Ciò che supera 99 resta nel posto di
    partenza, anche se è nella cassa. Dividere un mucchio non è previsto.
*   La quantità si legge nell'angolo dell'icona.
*   Nel database la tabella `items` riceve la colonna `quantity`, che vale 1 per ciò che
    è già salvato. Una tabella separata per i materiali farebbe perdere il controllo
    che impedisce a due cose di stare nello stesso posto della borsa.
*   Ogni mucchio ha il suo numero unico. `item_log` registra quando un mucchio nasce o
    sparisce, non ogni pezzo aggiunto: se un giorno ci saranno gli scambi, andrà
    rivisto.
*   Un oggetto intero non si duplica mai, perché il suo numero unico ha un proprietario
    solo. Per i pezzi presi da un mucchio altrui conta l'ordine dei salvataggi: chi li
    mette nella cassa viene salvato in quel momento, chi li prende dopo. Resta un caso
    raro: i due gesti nello stesso istante e il server che cade tra i due salvataggi.

### Distruggere un oggetto

Oggi nessun comando butta un oggetto, e l'artigiano gratuito riempie la borsa in circa 22
clic. Si trascina quindi l'oggetto fuori dalla finestra dell'inventario e si conferma.

*   La domanda dice il nome dell'oggetto e, per un mucchio, quanti pezzi si perdono. Si
    distrugge sempre il mucchio intero.
*   Vale per la borsa e per ciò che si indossa. Ciò che si indossa segue la regola di oggi:
    durante uno scontro non si tocca. Dalla cassa del drago non si può, perché il
    contenuto è di tutti.
*   Lasciare l'oggetto dentro la finestra, ma non su un posto, non fa nulla, come oggi.
*   Esc o chiudere l'inventario valgono "No".
*   Con "Sì" il client invia `Discard { posto, oggetto }`. Il server controlla che in quel
    posto ci sia ancora quell'oggetto: se nel frattempo è cambiato non fa nulla.
*   L'oggetto è perso e non cade a terra. `item_log` registra già la perdita.

### Creato da

Ogni oggetto salvato sul server ha già un numero unico, che lo segue da un
proprietario all'altro. Chi crea un oggetto aggiunge la sua firma: `Item` riceve il
campo facoltativo `created_by`, con il nome del personaggio.

*   La firma la scrive il server quando esegue `Craft`. Il client non invia nessun nome,
    quindi non può firmare per un altro. Dopo la creazione non cambia più.
*   Firmano entrambi gli artigiani. Il limite: la firma dice chi ha creato l'oggetto,
    non che abbia raccolto i materiali.
*   Hanno la firma armi, vestiti e attrezzi creati. I materiali no: si sommano in
    mucchi, e quelli di persone diverse si mescolano.
*   Restano senza firma gli oggetti iniziali, quelli lasciati dai nemici, quelli che la
    cassa genera a ogni vittoria e quelli già salvati. Nella loro scheda la riga non
    compare. Un oggetto creato e poi messo nella cassa da un giocatore tiene la sua firma.
*   In solitaria il personaggio non ha un nome, quindi la firma c'è ma è vuota, e la scheda
    dice "Creato da te". Un oggetto trovato invece non ha firma.
*   Si salva il nome, non il numero del personaggio. Così la scheda si legge senza
    chiedere altro al server, anche se chi ha creato l'oggetto non è collegato. Oggi un
    nome non si può cambiare. Se un giorno si potrà, le firme già scritte terranno
    quello vecchio.

### Città

La città occupa un cerchio di raggio 20 caselle attorno alla partenza attuale. Lì non
ci sono accampamenti: il più vicino può stare a 26 caselle. Il punto esatto della
partenza non si sposta e resta libero.

*   Il centro è lastricato e chiuso da una palizzata con tre porte. Gli edifici sono
    ostacoli con un'immagine, senza interno. Il sentiero verso il drago comincia dalla
    porta est.
*   I numeri che descrivono una casella non hanno più un bit libero per un nuovo tipo di
    terreno: lo usano le alture. Il lastricato è quindi un sentiero (`Ground::Path`)
    dentro la città, e lo riconosce `Map::is_paved`. Anche palizzata ed edifici non
    stanno nelle caselle: li conosce `City`.
*   La città è tutta in piano. La collina che prima si vedeva dalla partenza è stata
    spostata fuori dalla porta nord, e nessuna altura può nascere dentro il cerchio.
*   Si costruisce sopra la mappa già generata, dopo gli accampamenti. A parte le
    alture attorno al cerchio, il resto del mondo non cambia. Alberi e massi che si
    trovano sul lastricato, sulla palizzata o sotto un edificio vengono tolti. Il tratto
    di sentiero nella città diventa lastricato.
*   Il test `the_open_world_never_changes` si divide in due: un'impronta per ciò che sta
    fuori dalla città e una per ciò che sta dentro.
*   Chi era salvato dove ora c'è un edificio viene già riportato alla partenza da
    `Character::into_player`. Un nuovo test controlla che ogni casella libera della
    città sia raggiungibile dalla partenza, così nessuno resta chiuso in un cortile.

### Zona sicura

La zona sicura è tutto il cerchio della città, compresi i punti di raccolta davanti
alla porta est. È la sola del mondo aperto: vedi [multiplayer.md](multiplayer.md).

*   Chi è dentro riceve `Shielded`, il segno che oggi protegge chi sta nella propria
    base in battaglia. Uscendo lo perde. Lo decide il server a ogni passo, dalla
    posizione. Chi aspetta nella sala dell'arena resta protetto ovunque si trovi.
*   **Chi è dentro non può essere ferito.** Danni ed effetti negativi non si applicano.
    L'animale di chi è in sella è protetto come il suo cavaliere.
*   **Chi è dentro non può ferire.** Le sue spell partono, ma non fanno nulla agli
    avversari, nemmeno a chi sta fuori. Così si può vedere com'è la spell di un oggetto
    appena creato.
*   **Chi è dentro aiuta solo chi è dentro.** Cure e potenziamenti lanciati dalla città
    non hanno effetto su chi sta fuori. Altrimenti si potrebbe tenere in vita un compagno
    che combatte senza poter essere colpiti. Al contrario, chi è fuori può aiutare chi è
    dentro. Un potenziamento già ricevuto resta anche uscendo.
*   **Conta dove si trova ognuno quando il colpo arriva**, non quando la spell parte. Chi
    lancia da fuori e poi entra non ferisce più. Chi lancia da dentro e poi esce ferisce
    con i colpi che arrivano dopo l'uscita.
*   **I nemici** non scelgono come bersaglio chi è dentro. Se inseguendo qualcuno
    arrivano al confine, tornano al loro accampamento.
*   Le battaglie tengono le loro basi e le loro regole.

Il limite accettato: chi perde uno scontro vicino alla città si salva con un passo.
Può anche uscire, colpire e rientrare. Per questo il cerchio resta piccolo e i tier 2 e
3 sono lontani.

### NPC

Un nuovo attributo `#[npc]` descrive nome e mestiere. La loro posizione fa parte della
mappa, come la cassa del drago: client e server la conoscono già e non viaggia in
rete.

Client e server devono quindi avere la stessa città. L'impronta dei contenuti non basta,
perché copre le definizioni e non la mappa. Ogni modifica a città, posizione degli NPC o
regole che dicono che cosa offre una casella cambia anche `PROTOCOL`: così un client
vecchio viene rifiutato all'ingresso. I test che fissano la mappa lo ricordano nel loro
messaggio di errore.

Per le regole un artigiano è solo una casella bloccata con un nome, e il client ci
disegna sopra la figura. Le spell, i nemici e la mira cercano personaggi, quindi non
possono sceglierlo né ferirlo. Il limite: non cammina e non combatte.

L'artigiano gratuito esiste anche sul server pubblico. Finché c'è, chiunque può avere
subito ogni oggetto della lista, quindi raccolta, scaglie e drago non servono più per
ottenerli.

Un oggetto gratuito non si distingue da uno pagato. Prima di aprire il gioco a giocatori
veri si fanno quindi due cose insieme:

*   Si toglie l'artigiano gratuito: si cancella una riga nella mappa e si cambia
    `PROTOCOL`.
*   Si cancellano gli oggetti di tutti, anche quelli guadagnati, e ogni personaggio
    riceve di nuovo quelli iniziali. Prima si fa una copia del database. Account e
    personaggi restano.

### Menu dell'artigiano

1.  Il client invia `Talk(npc)`. Il personaggio cammina fino a 1,8 caselle, la stessa
    distanza della cassa. Può restare in sella.
2.  Il server segna il giocatore con `AtCrafter(npc)`. Il client vede il segno e apre
    il menu.
3.  Il client invia `Craft(oggetto)`, dove l'oggetto è già quello del tier scelto. Il
    server controlla nell'ordine: segno presente, oggetto con ricetta, materiali
    presenti (solo dall'artigiano normale), posto nella borsa.
4.  Il server toglie i materiali e aggiunge l'oggetto firmato in un solo passo. Controlla
    il posto dopo aver tolto i materiali, perché possono liberarne uno. Se qualcosa manca
    non cambia nulla.
5.  Oltre 4 caselle, alla morte, all'inizio di una battaglia o con Esc il segno
    sparisce e il menu si chiude.

A sinistra c'è la lista con icona e nome, divisa per tipo. A destra la scheda, che
riusa quella dell'inventario e aggiunge ricetta e pulsante. Quando la borsa è piena il
client lo sa già e mostra l'avviso senza chiedere al server.

### Dove si trovano i materiali

Fuori dalla città non si aggiunge nulla alla mappa. Che cosa offre una casella si ricava
da ciò che contiene già, con una funzione sola usata da server e client:

| Zona | Tier | Legno | Pietra e metallo |
|---|---|---|---|
| Prati di Brina | 1 | Querce e betulle | Massi |
| Bosco Antico | 2 | Pini e querce | Nessuno |
| Alture Spezzate | 2 | Pini e betulle | Massi |
| Terra Bruciata, vicino al drago | 3 | Alberi secchi | Massi |

*   **Metallo.** Un masso su quattro mostra una vena e dà metallo invece di pietra.
    Quale sia dipende solo dalla sua posizione, quindi è sempre lo stesso per tutti.
*   **Alberi giganti.** Con lo stesso metodo circa un albero su venti è gigante. Ha un
    tronco largo, è molto più alto degli altri e non si taglia. Occupa una sola casella
    come oggi, quindi nessun passaggio si chiude.
*   **Ciò che non si raccoglie.** Cristalli, pilastri, ceppi e i massi che chiudono
    l'arena del drago.
*   **Aspetto.** Alberi e massi hanno un disegno per tier, così una quercia del bosco
    non sembra una quercia dei prati. Un albero esaurito diventa un ceppo, un masso
    esaurito un mucchio di pietre.
*   **Vicino alla città.** Nei prati i massi sono rari. La città mette quindi alcuni
    punti di tier 1 di ogni materiale davanti alla porta est, dentro il suo cerchio di
    20 caselle, così il resto della mappa resta com'è. Un test controlla che ce ne siano
    almeno 3 per materiale entro 40 caselle, e almeno 50 per ogni materiale e tier in
    tutta la mappa.

Il tier 3 sta tutto accanto al drago, dove passano anche gli altri giocatori. È voluto.

### Come funziona la raccolta

1.  Con il clic sinistro il client invia `Gather(casella)`. Il server controlla che lì
    ci sia qualcosa da raccogliere e che l'attrezzo indossato basti, poi il personaggio
    ci cammina, fino a 1,8 caselle come per la cassa. Se l'attrezzo non basta il
    personaggio resta fermo, e il client mostra che cosa serve. Il clic destro continua
    a far camminare: in un bosco fitto quasi ogni clic cade su un albero, e correre
    diventerebbe raccogliere.
2.  Arrivato, riceve `Gathering { casella, attrezzo, tempo }`. Ogni volta che il tempo
    raggiunge la durata di un pezzo, il pezzo entra nella borsa e il conto ricomincia.
    Si raccoglie a piedi: chi arriva in sella scende, come premendo A, e l'animale resta
    lì ad aspettarlo.
3.  Camminare, lanciare una spell, morire o entrare in battaglia toglie `Gathering`.
    Ricevere un colpo no: chi raccoglie decide se scappare.
4.  Con la borsa piena la raccolta si ferma e il pezzo resta lì. L'avviso lo mostra il
    client da solo: vede sparire `Gathering` e sa che nella sua borsa non c'è posto.
5.  Più giocatori possono raccogliere dallo stesso punto, ognuno al suo ritmo. L'ultimo
    pezzo va a chi finisce per primo; per gli altri la raccolta si ferma.
6.  Il punto torna pieno quando passa il tempo di ritorno dall'ultimo pezzo preso.
    Vale anche per un punto lasciato a metà, che altrimenti resterebbe a "1/5" per
    sempre.

Un albero intatto non occupa memoria: è solo una casella della mappa. Quando si
prende il primo pezzo nasce un'entità `Deposit { casella, pezzi }`, che sparisce
quando si riempie di nuovo. Ha gli stessi componenti di un oggetto a terra (`Position`,
`Replicated` e `DespawnOnExit`), quindi arriva solo a chi è vicino, con lo stesso filtro.
Dopo un riavvio del server tutto è pieno.

Il server salva il personaggio a ogni cambio della borsa, come oggi: ogni pezzo raccolto
è un salvataggio. Con l'attrezzo migliore sono al massimo due al secondo per persona, e
solo finché il punto non si esaurisce. Una prova misura 50 persone insieme. Solo se la
coda del database non regge si aggiunge un intervallo minimo tra due salvataggi.

| Valore iniziale, da regolare giocando | Quanto |
|---|---|
| Pezzi per punto | 5 |
| Tempo di ritorno entro 40 caselle dalla partenza | 45 secondi |
| Tempo di ritorno nel resto del mondo | 120 secondi |

Il tempo per un pezzo è un tempo base moltiplicato per un fattore. Il tempo base dipende
dal tier del materiale: 2, 4 o 6 secondi. Il fattore dipende dall'attrezzo: 1 a mani nude,
poi 0,6, 0,4 e 0,25. Nel codice si scrivono solo questi 7 numeri, e la scheda
dell'attrezzo mostra una percentuale sola. In secondi:

| Materiale | Mani nude | Attrezzo tier 1 | Attrezzo tier 2 | Attrezzo tier 3 |
|---|---|---|---|---|
| Tier 1 | 2 | 1,2 | 0,8 | 0,5 |
| Tier 2 | non si può | 2,4 | 1,6 | 1 |
| Tier 3 | non si può | non si può | 2,4 | 1,5 |

Gli attrezzi sono tre: ascia per il legno, mazzuolo per la pietra, piccone per il
metallo. Un attrezzo conta solo per il suo materiale: con il piccone in mano, davanti a
un albero, è come essere a mani nude. L'attrezzo di tier 3 non apre altri materiali: è
solo il più veloce.

### Posto dell'attrezzo

`Slot` riceve un sesto valore, `Tool`, dopo quello della cavalcatura, e la finestra
dell'inventario un sesto riquadro. `#[tool]` lo occupa da solo, senza doverlo scrivere
nella definizione.

*   Un attrezzo non dà spell né bonus, quindi i tasti e le statistiche non cambiano.
*   Si indossa e si toglie con le regole degli altri oggetti, quindi non durante un
    combattimento.
*   Cambiarlo mentre si raccoglie fa ricominciare il pezzo in corso. Altrimenti
    basterebbe indossare l'attrezzo migliore un istante prima della fine. Se quello
    nuovo non basta per il materiale, la raccolta si ferma.
*   Nel database il posto indossato è già un testo, quindi basta il nuovo nome `tool`.
    Chi ha un personaggio salvato trova il posto vuoto.

## Risks & Mitigations

| Rischio | Che cosa si fa | Quando riparlarne |
|---|---|---|
| Chi perde uno scontro vicino alla città si salva con un passo, oppure esce, colpisce e rientra | Accettato. Il cerchio è piccolo e i tier 2 e 3 sono lontani | Se nelle partite di prova succede in più di uno scontro su dieci vicino alla città |
| L'artigiano gratuito toglie valore a raccolta e drago | Accettato finché si prova il gioco. Poi si toglie, e gli oggetti di tutti ripartono da quelli iniziali | Prima di aprire il server a giocatori veri |
| Il tier 3 si trova solo accanto al drago | Voluto. Si può spostare il confine delle zone solo per i materiali | Se nessuno riesce a raccoglierne 10 pezzi in una partita di prova |
| Molte persone nello stesso cerchio di 20 caselle | Una misura del tempo del server e dei fotogrammi in città | Se un passo del server supera il limite di `crowd.rs` |
| Ogni pezzo raccolto è un salvataggio | Prova con 50 persone | Se la coda non si svuota entro 2 secondi |
| Client e server con città diverse | `PROTOCOL` cambia insieme alla città | A ogni modifica della mappa |
| Non si torna alla versione precedente: chi ha un materiale o un attrezzo non entrerebbe nel server vecchio | Una copia del database prima di pubblicare. Gli errori si correggono con una versione nuova | A ogni pubblicazione |

## Alternatives Considered

Ha scelto sempre l'autore. Quando ha dato un motivo, la voce lo dice. Negli altri casi il
motivo riportato è lo svantaggio dell'opzione scartata.

### Raccolta: tutti gli alberi della mappa

*   **Pros**: Una regola sola, senza eccezioni da riconoscere a occhio.
*   **Cons**: Ogni albero diventa un materiale e nessuno fa solo da paesaggio.
*   **Reason for Rejection**: Rejected by author. Motivo suo: alcuni alberi devono essere
    molto grandi e non tagliabili, come in Albion Online.

### Tier: oggetti diversi per ogni livello

*   **Pros**: Salire di tier fa scoprire spell nuove, non solo numeri più alti.
*   **Cons**: Ogni oggetto esiste a un solo livello. Chi ama la spada di tier 1 deve
    lasciarla per avanzare. Una variante teneva gli oggetti in tre tier e aggiungeva
    pochi pezzi speciali solo al tier 3.
*   **Reason for Rejection**: Rejected by author: chi si affeziona a un'arma dovrebbe
    abbandonarla per salire di tier.
*   **Quando riconsiderarla**: Se chi prova il gioco si ferma al tier 1. La variante con i pezzi
    speciali si può aggiungere senza cambiare il resto.

### Punti di raccolta: pezzi personali

*   **Pros**: Nessuno porta via i pezzi a un altro e chi arriva dopo non trova vuoto.
*   **Cons**: Il server ricorda i pezzi di ogni giocatore. Uno vede un ceppo dove un
    altro vede l'albero intero.
*   **Reason for Rejection**: Rejected by author: toglie la contesa per i punti buoni.

### Punti di raccolta: più pezzi e ritorno uno alla volta

*   **Pros**: Un punto comune è raramente vuoto del tutto.
*   **Cons**: Chi resta fermo sullo stesso punto raccoglie al ritmo di ricrescita.
*   **Reason for Rejection**: Rejected by author. Motivo suo: la risorsa si rigenera nel
    tempo, e vicino alla città torna prima.
*   **Quando riconsiderarla**: Se con molti giocatori i punti vicini alla città sono
    quasi sempre vuoti anche con 45 secondi.

### Attrezzo: al posto dell'arma

*   **Pros**: Nessun posto nuovo. Raccogliere diventa un rischio.
*   **Cons**: Bisogna aprire la borsa a ogni cambio, e chi viene attaccato non ha le
    spell dell'arma.
*   **Reason for Rejection**: Rejected by author: scomodo per chi raccoglie poco e
    spesso.

### Attrezzo: basta averlo nella borsa

*   **Pros**: Niente da indossare, il gioco usa il migliore da solo.
*   **Cons**: Occupa fino a 3 dei 24 posti della borsa.
*   **Reason for Rejection**: Rejected by author: chi li ha tutti e tre non sceglie più
    che cosa raccogliere.

### Città: sicura solo per chi non sta combattendo

*   **Pros**: Chi scappa da uno scontro non si salva con un passo.
*   **Cons**: Alcuni scontri finiscono davanti agli artigiani. È la regola più difficile
    da spiegare.
*   **Reason for Rejection**: Rejected by author: chi legge il menu potrebbe trovarsi in
    mezzo a uno scontro, e la regola è difficile da capire giocando.
*   **Quando riconsiderarla**: Alla soglia scritta in Risks & Mitigations. Il segno
    `InCombat` esiste già, quindi il cambio è piccolo.

### Città: nessuna protezione

*   **Pros**: Resta la regola di oggi, senza codice nuovo.
*   **Cons**: Chi muore ricompare in città e può essere ucciso di nuovo mentre legge il
    menu.
*   **Reason for Rejection**: Rejected by author: chi inizia non avrebbe un posto dove
    fermarsi.

### Città: cure anche verso chi è fuori

*   **Pros**: Una regola in meno. Chi è appena fuori riceve la cura di un amico che è
    dentro.
*   **Cons**: Chi cura dal confine aiuta uno scontro e nessuno può colpirlo.
*   **Reason for Rejection**: Rejected by author: la città non deve dare un vantaggio in
    uno scontro.

### Lancia del drago: non si crea, o la crea solo l'artigiano gratuito

*   **Pros**: Nessun materiale nuovo.
*   **Cons**: Se non si crea, per provarla bisogna uccidere il drago. Se la crea solo
    l'artigiano gratuito, la raccolta non serve ad averla.
*   **Reason for Rejection**: Rejected by author: con un materiale del drago la creano
    entrambi, e uccidere il drago resta necessario dall'artigiano normale.

### Cassa del drago: anche la Lancia già pronta

*   **Pros**: Un premio da usare subito, sempre oppure una volta su dieci.
*   **Cons**: Chi ha già la Lancia usa le scaglie solo per un tier più alto. Con la
    fortuna, lo stesso impegno dà premi molto diversi.
*   **Reason for Rejection**: Rejected by author: chi trova la Lancia pronta non ha più
    bisogno di crearla, e le scaglie perdono valore.

### Artigiano gratuito: non sul server pubblico

*   **Pros**: Raccolta e drago restano necessari per chi gioca online. Valeva sia
    vietandolo sul server pubblico sia accendendolo con un'impostazione.
*   **Cons**: Non si provano gli oggetti con altre persone, oppure c'è un'impostazione da
    ricordarsi di spegnere.
*   **Reason for Rejection**: Rejected by author. Motivo suo: vuole provare entrambi gli
    artigiani.
*   **Quando riconsiderarla**: Prima di aprire il server pubblico a giocatori veri, come
    scritto in [NPC](#npc).

### Oggetti gratuiti: un segno per riconoscerli

*   **Pros**: Un giorno si cancellano solo quelli gratuiti, e chi ha guadagnato i suoi
    oggetti li tiene.
*   **Cons**: Un campo in più nell'oggetto, in rete e nel database, da scrivere fin dal
    primo giorno. Ciò che si vince usando oggetti gratuiti resterebbe comunque.
*   **Reason for Rejection**: Rejected by author: finché si gioca solo per provare,
    ripartire da zero costa poco.

## Detailed Implementation Plan

Ricette, distanze nella città, pezzi per punto e tempi sono valori di partenza, da
regolare giocando. Gli altri numeri sono fissi, compresi i limiti del Verification Plan.
"Il codice di partenza" è `main` al commit `75b2f31`, che contiene combattimento, alture e
cavalcature. L'elenco dei file qui sotto è stato aggiornato su quel codice.

### Contenuti della prima versione

Materiali, con il nome mostrato e quello della struct:

| Origine | Tier 1 | Tier 2 | Tier 3 |
|---|---|---|---|
| Legno (`Wood`) | Legno chiaro, `LightWood` | Legno scuro, `DarkWood` | Legno di brace, `EmberWood` |
| Pietra (`Stone`) | Calcare, `Limestone` | Granito, `Granite` | Ossidiana, `Obsidian` |
| Metallo (`Ore`) | Rame, `Copper` | Ferro, `Iron` | Metallo di brace, `EmberOre` |

La scaglia di drago è `DragonScale`. Attrezzi: Ascia (`Axe`), Mazzuolo (`Mallet`) e
Piccone (`Pickaxe`). Quelli di tier 2 e 3 aggiungono la cifra, per esempio `Axe2` con
chiave `axe_2`.

Ricette, uguali nei tre tier:

| Oggetto | Metallo | Legno | Pietra | Altro |
|---|---|---|---|---|
| Spada | 8 | 2 | | |
| Arco | | 10 | | |
| Bastone sacro | 3 | 7 | | |
| Lancia del drago | 8 | 4 | | 5 scaglie |
| Elmo di piastre | 8 | 2 | | |
| Armatura di piastre | 12 | | 4 | |
| Scarpe di piastre | 6 | | 2 | |
| Elmo di cuoio | 2 | 5 | | |
| Giacca di cuoio | 3 | 8 | | |
| Stivali di cuoio | 2 | 4 | | |
| Bastone di fuoco | 4 | 7 | | |
| Mazza | 9 | 3 | | |
| Stoffa, testa | | 6 | 1 | |
| Stoffa, corpo | | 10 | 2 | |
| Stoffa, piedi | | 5 | 1 | |
| Ascia | | 3 | 3 | |
| Mazzuolo | | 4 | 2 | |
| Piccone | | 3 | 4 | |

*   **Limite noto:** cuoio e stoffa si creano con legno, metallo e pietra, perché la
    raccolta di pelli e piante è tra i Non-Goals.
*   Gli attrezzi non chiedono metallo: è il materiale più raro, e chi inizia non deve
    cercarlo a mani nude per fare il primo piccone.
*   Bastone di fuoco, Mazza e i tre pezzi di stoffa nascono nel lavoro sul combattimento,
    senza ricetta. Le ricette della tabella si aggiungono qui.

### Forma della città

Tutte le misure sono in caselle, contate dal punto di partenza, che resta dov'è.

| Elemento | Dove |
|---|---|
| Zona sicura | Raggio 20 |
| Lastricato | Raggio 14 |
| Palizzata | Anello tra 14 e 15, una figura per casella |
| Porte | Tre, larghe 5: a est sul sentiero, a nord e a sud |
| Artigiano gratuito | (-6, 0), con la sua bottega di 3x3 caselle a (-9, 0) |
| Artigiano normale | (0, -6), con la sua bottega a (0, -9) |
| Mercanti | Ezio (-3, 3), Livia (5, 11), Corvo (-11, 5), ognuno con il suo banco |
| Stalliere | Tullio (11, 4), vicino alla porta est |
| Due case | (-8, -8) e (8, -8), 3x3 caselle |
| Punti di raccolta | 5 per materiale tra 16,5 e 19, a est, fuori dal sentiero |

Le due botteghe hanno insegne diverse. Sopra il nome dell'artigiano gratuito c'è
scritto "Gratis", sopra l'altro "Con materiali".

### Ordine di lavoro

L'autore vuole prima i motori di base e poi il resto. Si comincia quindi quando le
fondamenta e il motore del combattimento compilano e superano i test. Ogni fase si chiude
quando il criterio indicato è soddisfatto.

1.  **Motore degli oggetti.** Materiali, attrezzi, ricette, mucchi, firma, database, e il
    comando per distruggere un oggetto con la sua domanda. Servono subito anche le 19
    icone e le tre figure in mano, in forma semplice: il codice del client le nomina e
    senza non si compila.
    *Criterio:* un personaggio salvato con il codice di partenza rientra con tutti i suoi
    oggetti. Riesce il CUJ 9.
2.  **Motore del mondo.** Le regole di città, zona sicura, creazione e raccolta, provate
    dai test sulla mappa piccola con la città. Ancora niente menu.
    *Criterio:* i test di `crafting.rs`, `gathering.rs` e `city.rs`.
3.  **Città e interfaccia.** La città nella mappa vera, il menu degli artigiani, i clic, la
    barra dei pezzi. Bastano figure semplici.
    *Criterio:* fuori dal cerchio l'impronta della mappa è quella calcolata prima di
    costruire la città. Riescono tutti i CUJ, in solitaria e online.
4.  **Aspetto e suoni definitivi.** *Criterio:* l'autore approva le foto delle scene nuove.

**Da coordinare con il combattimento:**

*   `tier`, `like`, le cifre nelle chiavi e le spell scelte arrivano da lì. Il suo
    controllo chiedeva spell a tutto ciò che non è una cavalcatura: la fase 1 lo allenta
    per materiali e attrezzi, e rende facoltativo il posto dove si indossa.
*   La sua migrazione del database è la `0003`. Quella di questo lavoro è la `0004`.
*   Tutti e due i lavori cambiano `Item`, `storage.rs` e la scheda dell'oggetto. Questo
    arriva secondo, quindi parte dal codice dell'altro.
*   Fino alla fase 1 la cassa del drago resta com'è. Poi dà le scaglie.

### Target Files to Create/Modify

#### Contenuti

| File | Azione | Che cosa e perché |
|---|---|---|
| `crates/macros/src/lib.rs` | Modificare | Aggiunge `#[material]`, `#[tool]` e `#[npc]`, e il campo `recipe`. In `recipe` i nomi `Wood`, `Stone` e `Ore` sono origini, ogni altro nome è un oggetto. L'attributo scrive il nome completo (`Source::Stone`), come già fa per `spells`: `Stone` da solo è già un aspetto delle spell. |
| `crates/content/build.rs` | Modificare | La famiglia `items` accetta anche `material` e `tool`. Una famiglia nuova, `npcs`, genera `NpcId`. |
| `crates/content/src/definition/item.rs` | Modificare | `Slot::Tool`, con chiave `tool`. In `ItemDef` il posto dove si indossa diventa facoltativo e le spell possono mancare. L'elenco `Source`: `Wood`, `Stone`, `Ore`. Campi nuovi: `source`, `gathers`, `recipe`. Il tier manca alla scaglia, come già alle cavalcature. Controlla qui ogni singola definizione. |
| `crates/content/src/definition/npc.rs` | Creare | `NpcDef`: nome, mestiere e se chiede i materiali. |
| `crates/content/src/definition/mod.rs` | Modificare | Espone le definizioni nuove. |
| `crates/content/src/items/materials/` | Creare | `mod.rs` e dieci file: nove materiali e la scaglia. |
| `crates/content/src/items/tools/` | Creare | `mod.rs` e tre file, uno per attrezzo con i suoi tre tier. |
| `crates/content/src/items/mod.rs` | Modificare | Le due cartelle nuove. Una funzione trova il materiale di un'origine e di un tier, un'altra l'elenco creabile. Controlli su tutto l'elenco: tutte e nove le coppie di origine e tier, nessun oggetto che chiede se stesso. |
| `crates/content/src/items/weapons/`, `helmets/`, `armors/`, `shoes/` | Modificare | `recipe` nella definizione di tier 1 dei 15 oggetti. I tier 2 e 3 la copiano con `like`. Le cavalcature non ne hanno. |
| `crates/content/src/npcs/` | Creare | `mod.rs`, `free_crafter.rs` e `crafter.rs`. |
| `crates/content/src/lib.rs` | Modificare | Il modulo `npcs`, e gli NPC nell'impronta dei contenuti. |
| `crates/content/tests/published.rs` | Modificare | Aggiunge in fondo 19 oggetti e il posto indossabile `tool`. Accetta oggetti che non si indossano. Quelli già presenti non cambiano. |

`crates/content/src/prelude.rs` non cambia: i nomi delle origini non si esportano.

#### Regole

| File | Azione | Che cosa e perché |
|---|---|---|
| `crates/rules/src/config.rs` | Modificare | Raggio della città, pezzi per punto, tempi di ritorno, 3 tempi base e 4 fattori per la raccolta, 99 pezzi per ogni posto della borsa, 5 scaglie. `WALK_AWAY`, la distanza che chiude una finestra, passa qui da `chest.rs`: serve anche a `crafting.rs`. |
| `crates/rules/src/items/inventory.rs` (`Item`) | Modificare | Quantità e firma. `Item` resta `Copy`: un nome ha al massimo 16 caratteri semplici, quindi la firma li tiene in uno spazio fisso. Firma vuota e firma assente sono due valori diversi. La firma viaggia in rete, il numero unico no, come oggi. |
| `crates/rules/src/items/inventory.rs` (`Inventory`) | Modificare | Sesto posto indossabile. `add` riempie prima i mucchi. Trascinare unisce due mucchi e lascia il resto oltre 99 dov'era. Il mucchio che riceve tiene il suo numero unico. Funzioni nuove: quanti pezzi si hanno, togliere pezzi, dove andrebbe un oggetto, distruggere ciò che sta in un posto se è ancora l'oggetto atteso. |
| `crates/rules/src/items/crafting.rs` | Creare | `AtCrafter(NpcId)`. Creazione su una copia della borsa, che sostituisce quella vera solo se tutto riesce: così non può restare a metà. Firma l'oggetto con il nome in `Player`. Usa i pezzi nella borsa, non ciò che si indossa. Chiude il menu oltre 4 caselle o alla morte, sul modello di `close_when_far`. |
| `crates/rules/src/items/chest.rs` | Modificare | Un mucchio di 5 scaglie al posto della Lancia. Il cucciolo resta al quarto posto, di rado. |
| `crates/rules/src/items/mod.rs` | Modificare | Modulo e sistemi nuovi. |
| `crates/rules/src/world/city.rs` | Creare | `City`: centro, edifici, artigiani e porte. Costruisce la città sopra la mappa: spiana il terreno, toglie gli alberi e i massi in mezzo, stende il lastricato e mette davanti alla porta est 5 punti per ogni materiale, anche su una mappa vuota. Dice se un punto è al sicuro. |
| `crates/rules/src/world/sources.rs` | Creare | La funzione unica che dice che cosa offre una casella. Conta solo il terreno naturale (`Wild`): così restano esclusi arena, isola delle battaglie e città lastricata. |
| `crates/rules/src/world/grid.rs` | Modificare | `Map` riceve una città facoltativa, `Map::is_safe` e `Map::is_paved`. Nessun terreno nuovo: il lastricato è `Ground::Path`, perché le caselle non hanno più un bit libero. `Map::open`, usata dai test, non ne ha, altrimenti i loro scontri avverrebbero in zona sicura. `Map::open_with_city` è la stessa mappa piccola con la città, per i test nuovi. |
| `crates/rules/src/world/generate.rs` | Modificare | Costruisce la città dopo gli accampamenti. |
| `crates/rules/src/world/mountains.rs` | Modificare | La prima collina va fuori dalla porta nord. Nessuna altura tocca il cerchio della città. |
| `crates/rules/src/world/mod.rs` | Modificare | Moduli nuovi, e il sistema che mette e toglie `Shielded` a chi non è in battaglia. Gira in `GameSet::Move` dopo `movement::separate`, come `guard_bases`: prima del movimento la protezione arriverebbe un passo in ritardo. |
| `crates/rules/src/gathering.rs` | Creare | `Gathering { casella, attrezzo, tempo }` e `Deposit { casella, pezzi }`, che nasce con `Position`, `Replicated` e `DespawnOnExit`. Un solo sistema assegna i pezzi, così due persone non creano due volte lo stesso punto. Un altro interrompe la raccolta, un terzo riempie i punti. |
| `crates/rules/src/lib.rs` | Modificare | Aggiunge la raccolta ai sistemi del gioco. |
| `crates/rules/src/actors/player/mod.rs` | Modificare | Comandi `Talk`, `CloseCrafter`, `Craft`, `Gather`, `Discard`. Ordini `Talk` e `Gather`. `changes_equipment` comprende `Discard` di ciò che si indossa. |
| `crates/rules/src/actors/player/commands.rs` | Modificare | Controlla e obbedisce ai comandi nuovi. |
| `crates/rules/src/actors/player/orders.rs` | Modificare | Cammina fino all'artigiano o al punto, poi mette `AtCrafter` o `Gathering`. Se il punto non si raggiunge, l'ordine cade come già per la cassa. Chi arriva a un punto in sella scende. |
| `crates/rules/src/mounts.rs` | Modificare | Scendere dall'animale diventa una funzione, usata sia dal comando A sia da chi comincia a raccogliere. |
| `crates/rules/src/actors/mod.rs` | Modificare | `Stance`, che dice da che parte sta un personaggio, riceve una funzione che dice se è un giocatore. La fazione c'è già. Serve a `effects.rs`. |
| `crates/rules/src/combat/effects.rs`, `crates/rules/src/combat/shove.rs` | Modificare | Da qui passano tutti i colpi: spell, proiettili, attacchi automatici, stati e spinte. Quelli di un giocatore protetto non fanno nulla agli avversari. Oggi vale solo in battaglia. Fuori dalle battaglie non fanno nulla nemmeno agli alleati che non sono protetti. Nelle basi le cure restano come oggi. Il drago protetto resta com'è. |
| `crates/rules/src/actors/enemies.rs` | Modificare | Chi è al sicuro non è un bersaglio. Un nemico arrivato al confine torna indietro. |
| `crates/rules/src/battle/people.rs` | Modificare | Entrare in battaglia toglie `AtCrafter` e `Gathering`. |
| `crates/rules/src/net.rs` | Modificare | Invia `AtCrafter`, `Gathering` e `Deposit`. Il tempo parte dal server e scorre sul client, come le ricariche. `PROTOCOL` aumenta di uno, e il suo commento dice di cambiarlo insieme a città, NPC e regole di `sources.rs`. |

#### Server

| File | Azione | Che cosa e perché |
|---|---|---|
| `crates/server/migrations/0004_crafted_items.sql` | Creare | Colonna `quantity`, da 1 a 99, con valore 1 per le righe esistenti. Colonna `created_by`, facoltativa, vuota per le righe esistenti. |
| `crates/server/src/storage.rs` | Modificare | Scrive e legge quantità e firma. La firma non è tra le colonne aggiornate quando la riga esiste già. Una quantità o una firma non valida ferma l'accesso, come un oggetto sconosciuto. |
| `crates/server/src/people.rs` | Modificare | Chi perde la connessione smette di raccogliere e chiude il menu. |

`crates/server/src/records.rs` non cambia: salva già a ogni modifica della borsa.

#### Client

| File | Azione | Che cosa e perché |
|---|---|---|
| `crates/client/src/input.rs` | Modificare | Il puntatore riconosce artigiani e punti di raccolta. L'artigiano risponde a entrambi i tasti, il punto solo al sinistro. Prima vengono nemici, oggetti a terra e cassa. Chi è al sicuro non si può puntare come nemico. Avvisi per borsa piena e punto esaurito. |
| `crates/client/src/ui/item_card.rs` | Modificare | La scheda di un oggetto c'è già, separata dall'inventario: la usano anche gli artigiani. Mostra in più attrezzi, materiali e "Creato da", se c'è la firma. |
| `crates/client/src/ui/crafting.rs` | Creare | La finestra: lista per tipo, scelta del tier, ricetta con "ne hai 3 di 8", pulsante "Crea". La scheda scorre se è più alta dello schermo. |
| `crates/client/src/ui/inventory/view.rs` | Modificare | Sesto riquadro, quantità sull'icona. |
| `crates/client/src/ui/inventory/hands.rs` | Modificare | Il clic destro indossa solo ciò che si può indossare, e dalla cassa riempie prima i mucchi. Lasciare un oggetto fuori dalla finestra apre la domanda. |
| `crates/client/src/ui/inventory/discard.rs` | Creare | La domanda "Vuoi distruggere…?" con "Sì" e "No", sopra le altre finestre. Mentre è aperta, i clic non arrivano al mondo. |
| `crates/client/src/ui/inventory/mod.rs` | Modificare | Non resta aperto insieme al menu dell'artigiano, che occupa lo stesso spazio. Esc chiude prima la domanda, poi l'inventario. |
| `crates/client/src/ui/mod.rs` | Modificare | Moduli nuovi. |
| `crates/client/src/ui/settings.rs` | Modificare | Esc chiude prima il menu dell'artigiano, poi apre le impostazioni. |
| `crates/client/src/ui/hud/update.rs` | Modificare | In città mostra "Città" e "Zona sicura" al posto del nome della zona, e una scritta quando si attraversa il confine. Non usa `Notice`, che suona sempre come un errore. |
| `crates/client/src/ui/minimap.rs` | Modificare | Colore del lastricato e posizione degli artigiani. |
| `crates/client/src/render/city.rs` | Creare | Edifici, palizzata, artigiani con nome e scritta, disegnati come in `render/names.rs`. |
| `crates/client/src/render/gathering.rs` | Creare | Barra "3/5" sopra il punto mentre qualcuno raccoglie. |
| `crates/client/src/render/ground.rs` | Modificare | Materiale del lastricato. Sceglie la figura di alberi e massi con la funzione di `sources.rs`, giganti compresi. Un punto esaurito si disegna come ceppo o mucchio di pietre, con la sua ombra. Le ombre fanno parte del terreno, quindi quando un `Deposit` arriva a zero o torna pieno si ridisegna il suo pezzo di mappa. Oggi si disegna solo quando il giocatore cambia pezzo. |
| `crates/client/src/render/signals/mod.rs` | Modificare | Disegna a terra il confine della zona sicura, con `circle` di `warnings.rs` come le basi. |
| `crates/client/src/render/sprites/animate.rs` | Modificare | Movimento ripetuto di chi raccoglie. In città non scurisce i personaggi: oggi lo fa con chiunque sia protetto. |
| `crates/client/src/render/sprites/attached.rs` | Modificare | Mentre si raccoglie, in mano c'è l'attrezzo e non l'arma. A mani nude, niente. |
| `crates/client/src/render/atlas.rs` | Modificare | Il controllo sulle figure in mano accetta oggetti che non si indossano e chiede una figura anche per gli attrezzi. |
| `crates/client/src/render/mod.rs` | Modificare | Moduli nuovi. |
| `crates/client/src/audio/mod.rs`, `crates/client/src/audio/hear.rs` | Modificare | Suoni di ascia, piccone e creazione. Un pezzo raccolto non fa il rumore di un oggetto indossato. |

#### Immagini, suoni e programmi di prova

| File | Azione | Che cosa e perché |
|---|---|---|
| `tools/atlas/src/scenery.rs` | Modificare | Quercia, betulla e masso di tier 2, masso di tier 3, tre massi con vena, mucchio di pietre, quattro alberi giganti, lastricato, palizzata, botteghe e case. I disegni di oggi restano per tutto il resto. |
| `tools/atlas/src/characters.rs` | Modificare | Due artigiani fermi che respirano, in un gruppo loro (`CRAFTERS`) e non in `BODIES`, che contiene solo personaggi del gioco. Tre attrezzi in mano. Il tier degli attrezzi si vede solo nell'icona. |
| `tools/atlas/src/icons.rs` | Modificare | 19 icone: 9 materiali, la scaglia, 9 attrezzi. |
| `tools/atlas/src/main.rs` | Modificare | Gruppi nuovi, e i test che contano i materiali del terreno. `lookups()` scrive una funzione in più, da `NpcId` alla figura dell'artigiano. Una riga di `WEAPONS` può valere per più oggetti: `Axe`, `Axe2` e `Axe3` usano la stessa figura. |
| `crates/client/src/render/frames.rs`, `apps/client/assets/atlas/`, `art/palette.png` | Rigenerare | Li scrive `tools/atlas`. |
| `tools/sounds/src/effects.rs`, `tools/sounds/src/main.rs` | Modificare | Tre suoni nuovi. |
| `apps/client/assets/sounds/` | Rigenerare | `chop.wav`, `mine.wav`, `craft.wav`. |
| `apps/client/examples/snapshot.rs` | Modificare | Scene nuove: città, menu dei due artigiani, raccolta, punto esaurito, i tre tier. |
| `apps/client/examples/trailer.rs` | Modificare | La scena della cassa trascina la Lancia, che non c'è più: prende le scaglie. |
| `apps/client/examples/benchmark.rs` | Modificare | Aggiunge una misura in città, dove ci sono più figure e più persone. |

#### Test

| File | Azione | Che cosa controlla |
|---|---|---|
| `crates/rules/tests/common/mod.rs` | Modificare | Una partita di prova con `Map::open_with_city`, accanto a quella senza città. |
| `crates/rules/tests/crafting.rs` | Creare | CUJ 1, 3, 5 e 8: gratis e no, da lontano, senza materiali, borsa piena, posto della borsa liberato dai materiali consumati. Firma con entrambi gli artigiani, uguale dopo un passaggio dalla cassa a un'altra persona. Nessuna firma su materiali e oggetti trovati. |
| `crates/rules/tests/gathering.rs` | Creare | CUJ 2, 4 e 5: tempi della tabella, interruzioni, due persone sull'ultimo pezzo, ritorno, cambio di attrezzo a metà. |
| `crates/rules/tests/city.rs` | Creare | CUJ 6: colpi da dentro, da fuori e già partiti, chi lancia e poi attraversa il confine nei due versi, cure da dentro a dentro, da dentro a fuori e da fuori a dentro, nemico al confine, drago e basi invariati. |
| `crates/rules/tests/world.rs` | Modificare | Impronta divisa tra fuori e dentro la città, con un'impronta anche per NPC e punti di raccolta. Se una cambia, il messaggio dice di aumentare `PROTOCOL`. Caselle tutte raggiungibili, quantità minime di punti per materiale e tier. |
| `crates/rules/tests/inventory.rs` | Modificare | Mucchi: somma, limite di 99, unione con il resto che rimane al suo posto, conteggio. Nessun pezzo si crea o si perde. CUJ 9: distruggere dalla borsa, da ciò che si indossa, durante uno scontro, dalla cassa, e quando nel posto c'è ormai un altro oggetto. |
| `crates/rules/tests/dragon.rs`, `crates/rules/tests/party.rs` | Modificare | Si aspettano la Lancia nella cassa: ora le scaglie. |
| `crates/server/tests/storage.rs` | Modificare | Quantità e firma salvate e rilette, anche dopo un cambio di proprietario, firma vuota e firma assente, righe scritte prima della migrazione. |
| `crates/server/tests/gatherers.rs` | Creare | La prova dei 50 personaggi descritta nel Verification Plan. Si avvia a mano (`#[ignore]`), perché misura il tempo. |
| `crates/client/tests/online/network.rs` | Modificare | Si può scegliere la mappa, così la raccolta si prova con la città. |
| `crates/client/tests/interface.rs` | Modificare | Anche qui si può scegliere la mappa. Menu usato con il mouse, clic destro su un albero che fa camminare, finestre che entrano nello schermo con un riquadro in più. La prova della Lancia dalla cassa usa le scaglie. Un oggetto trascinato fuori: "Sì", "No", Esc, e rilascio dentro la finestra ma non su un posto. |
| `crates/client/tests/online/crowd.rs` | Modificare | Una seconda misura del tempo del server, con le persone in città. |
| `crates/client/tests/online/main.rs`, `crates/client/tests/online/saves.rs` | Modificare | Due persone vedono lo stesso "3/5". I materiali si ritrovano dopo un riavvio. |

#### Documenti

| File | Azione | Che cosa e perché |
|---|---|---|
| `README.md` | Modificare | Comandi nuovi, e come si aggiungono materiali, attrezzi e ricette. |
| `docs/designs/multiplayer.md` | Modificare | La città è una zona sicura. Quantità e firma nei dati salvati. |
| `docs/designs/drago.md` | Modificare | Contenuto della cassa, posti indossabili, partenza in città. |
| `docs/designs/content.md` | Modificare | Attributi nuovi, `tier`, `like` e ricette. |
| `art/prompts.md` | Modificare | Gruppi di immagini nuovi. |

### Verification Plan

*   **Prima di costruire la città:** calcolare sul codice di partenza, con la collina già
    spostata, l'impronta del mondo senza il cerchio della città, e scriverla nel test.
    Calcolata dopo, non proverebbe nulla.
*   **Test e controlli del codice:** `cargo test --workspace --features dev`,
    `cargo clippy --workspace --all-targets --features dev -- -D warnings` e
    `cargo fmt --all --check`. In più i test di `tools/atlas` e `tools/sounds`.
*   **Personaggi già salvati:** creare un personaggio con il codice di partenza, spostarlo
    dove nascerà una bottega, aggiornare e rientrare. Deve avere tutti gli oggetti e
    trovarsi alla partenza.
*   **Client vecchio:** un client con un altro `PROTOCOL` viene rifiutato all'ingresso.
*   **Comandi non validi:** comandi inviati al server con caselle fuori dalla mappa,
    alberi giganti, oggetti senza ricetta, artigiani lontani. La borsa non cambia.
*   **Tempo del primo oggetto:** partita nuova, dalla schermata iniziale all'Elmo di
    piastre dell'artigiano normale, in meno di 5 minuti.
*   **Fotogrammi e RAM:** `benchmark` sulla versione finale, in città e nel bosco.
    Almeno 60 al secondo e meno di 500 MB, sul Mac M1 a 1920x1080.
*   **Tempo del server:** `crowd.rs` misura già un passo del server durante una battaglia.
    Una seconda misura mette le stesse persone in città mentre raccolgono, con lo stesso
    limite.
*   **Salvataggi:** 50 personaggi, creati direttamente nel database, mandano per un minuto
    due salvataggi al secondo ciascuno, cioè il caso peggiore della raccolta. La prova usa
    `storage::keep` e la richiesta `Work::Finish`, che esiste già e risponde quando tutto
    ciò che la precede è scritto. La risposta deve arrivare entro 2 secondi dall'ultimo
    salvataggio.
*   **Aspetto:** foto delle scene nuove. Guardandole, l'autore deve distinguere alberi
    giganti, tier, vene e punti esauriti senza leggere nulla.
*   **Prova manuale:** i CUJ 1, 2, 3, 4, 8 e 9 in solitaria. Con due persone collegate, di
    nuovo il 2 e il 3, con il passaggio dalla cassa, e il 6. Il 7 con un personaggio
    salvato prima. Il 5 chiede un programma modificato: a mano si prova solo la borsa
    piena, il resto lo coprono i test.
