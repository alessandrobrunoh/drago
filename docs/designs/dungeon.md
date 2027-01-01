# Dungeon istanziati

*   **Author:** Alessandro Bruno
*   **Status:** In corso
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Nel mondo aperto compaiono dei portali, in punti sempre diversi. Dietro ciascuno c'è una
copia di un dungeon: da tre a cinque piani scritti dall'autore, nemici sempre negli stessi
punti, un boss nell'ultimo piano e la sua cassa. Due portali dello stesso tipo portano a due
copie uguali ma separate. Lo stesso portale porta sempre alla stessa copia, e resta aperto:
chi passa dopo, anche un nemico, trova chi è già dentro.

I dungeon sono tre, e ognuno ha una regola che gli altri non hanno.

| Dungeon | Che cosa ha di suo | Boss |
|---|---|---|
| **Dentro il drago morto**, 3 piani | La carcassa della madre di Vharok. Il boss non si muove: a ogni battito parte un'onda di fuoco, e ci si salva dietro una costola | Il Cuore |
| **La Corte delle Maschere**, 3 piani | Un palazzo di nemici che sembrano giocatori, con armi, vestiti e spell veri | Il Senza Volto, che ruba la faccia, l'arma e le spell di chi ha davanti |
| **Il Faro Spento**, 5 piani | È buio: si vede solo accanto ai bracieri accesi, e chi è al buio è nascosto davvero | La Falena, che vola verso la luce e attacca chi le sta vicino |

## Goals

### Portali

*   Ci sono 12 portali, quattro per ogni dungeon, ad almeno 60 caselle l'uno dall'altro.
    Uno nuovo non compare a meno di 20 caselle da un giocatore.
*   Non stanno mai in città, sopra un ostacolo, in un punto irraggiungibile, nell'arena del
    drago o nell'accampamento.
*   Passandoci sopra con il mouse si legge il nome del dungeon. Ogni dungeon ha un portale
    con un aspetto suo.

### Entrare e uscire

*   Con un clic il personaggio raggiunge il portale, si ferma e aspetta **3 secondi**, con
    una barra come quella della cavalcatura. Muoversi, lanciare una spell, essere colpiti
    o storditi interrompe l'attesa.
*   Non si passa durante un combattimento, da morti, in coda per l'arena o in battaglia: il
    portale non è un modo per scappare.
*   Dopo l'attesa c'è una schermata di caricamento di 1,5 secondi con il nome del dungeon e
    il piano. Finché dura, e per altri **3 secondi**, nessuno può colpire chi è arrivato. La
    protezione finisce prima se si attacca o si lancia una spell.
*   All'ingresso c'è il portale per uscire. Funziona allo stesso modo e riporta accanto al
    portale da cui si è entrati. Un altro compare vicino al boss quando muore.

### Piani

*   Il numero di piani è fisso per ogni dungeon, e al massimo sono 5. Ogni piano ha da 14 a
    28 nemici, almeno 180 passi tra l'arrivo e la scala o il boss, strade laterali, un giro
    ad anello e una cassa piccola fuori strada.
*   **Niente si salta.** La scala e il buco verso il piano dopo restano chiusi finché su quel
    piano è vivo un nemico. Chi ci prova legge quanti ne mancano. Un piano liberato resta
    aperto per chi arriva dopo.
*   Quando su un piano restano 3 nemici o meno, la minimappa mostra dove sono a chi è su quel
    piano. Così non si gira a vuoto per l'ultimo.
*   Oltre alle scale, avanti e indietro, ci sono strade insolite:
    *   il **buco** porta al piano dopo, in un punto da cui non si torna indietro;
    *   il **passaggio segreto** collega due punti dello stesso piano. È poco visibile e non
        compare sulla mappa;
    *   la **scorciatoia** porta dall'ingresso al piano più profondo già raggiunto in quella
        copia, e dagli altri piani all'ingresso. Vale per tutti, avversari compresi.
*   Per usarle si sta fermi **1 secondo**, e non durante un combattimento. Poi valgono la
    schermata di caricamento e la protezione dell'ingresso.
*   Le **casse piccole** si aprono quando sono morti i nemici che vivono entro 10 caselle.
    Contengono 4 unità di un materiale di tier 2 e, una volta su quattro, un pezzo di tier 2.

### Dentro

*   Tra giocatori valgono le regole del mondo aperto: tutti contro tutti, tranne il proprio
    gruppo. Nessun punto è una zona sicura, e chi è dentro non viene avvisato quando entra
    qualcuno.
*   Un nemico ucciso resta morto finché esiste quella copia.
*   Il boss è protetto e fermo finché sull'ultimo piano è vivo un altro nemico. Chi lo
    raggiunge prima legge quanti ne mancano. Se nella sua stanza non resta nessuno vivo,
    torna al suo posto con la vita piena.
*   Quando il boss muore si apre la cassa. È una sola per tutti e ogni oggetto va a chi lo
    prende per primo. Contiene due pezzi a caso di tier 2, 10 unità di un materiale di
    tier 3 e, una volta su dieci, un lupo del gelo.
*   Nemici e boss lasciano una [sacchetta](loot.md) con Gold e oggetti, decisi dalla loro
    scheda. Quelli chiamati dal boss durante lo scontro non lasciano niente.
*   Si va a piedi: le cavalcature restano fuori.
*   Chi muore ricompare in città e può rientrare dallo stesso portale. La scorciatoia lo
    riporta avanti.

### Quando si chiude

*   Un minuto dopo la morte del boss il portale sparisce. Chi è dentro ha 5 minuti in
    tutto, poi viene portato fuori.
*   La copia si chiude quando esce l'ultima persona. Ciò che è rimasto a terra è perso.
*   Una copia iniziata e abbandonata si chiude dopo 30 minuti senza nessuno dentro.
*   Un minuto dopo la chiusura compare un altro portale dello stesso tipo, altrove.
*   Chi si scollega resta nel dungeon per 20 secondi e può essere ucciso. Se torna più
    tardi, o dopo un riavvio del server, si ritrova nel mondo aperto accanto al portale.

### Caronte

*   Caronte è un NPC della città che porta subito in un dungeon e a un piano a scelta. I piani
    prima di quello sono vuoti e aperti. **Serve solo per provarli**: va tolto prima di aprire
    il gioco a tutti, perché evita la ricerca dei portali e il rischio di incontrare
    qualcuno.
*   Si entra in una copia senza nessuno e con tutti i nemici al loro posto. Due persone che
    parlano con lui finiscono quindi in due copie diverse.
*   Un gruppo invece resta insieme: dopo che uno è entrato, chi del gruppo sceglie lo stesso
    dungeon finisce nella sua stessa copia, finché il portale di quella copia esiste, ma mai
    più avanti del piano a cui il gruppo è arrivato. Nessuno viene spostato senza averlo
    chiesto.
*   Uscendo si torna accanto a lui.

### Dentro il drago morto

*   Tre piani, la gola, lo stomaco e il cuore, con 78 nemici: la **larva di brace** salta
    addosso in gruppo, la **sanguisuga** tira a sé e beve la vita, la **vescica ardente**
    esplode quando sta per morire.
*   Il Cuore avvisa per 1,4 secondi, poi batte. L'onda attraversa la stanza e chi ha una
    costola in mezzo è salvo. Batte ogni 6,2 secondi a vita piena, ogni 2,7 alla fine.
*   Tra un battito e l'altro cadono braci dove si trovano i giocatori. Al 60% e al 30% della
    vita escono altre larve.

### La Corte delle Maschere

*   Tre piani, l'ingresso, il labirinto di specchi e il ballo, con 65 maschere in piccoli
    gruppi: chi colpisce, chi protegge, chi tira, chi usa il fuoco e chi guarisce. Hanno
    corpo, nomi e armi da giocatore: Spada, Arco o Bastone da mago. Le spell sono loro. Li
    distingue solo la maschera bianca. Un gruppo combatte insieme e difende chi guarisce.
*   Il Senza Volto fissa un giocatore per 2 secondi, poi per 12 ne ha l'aspetto, il nome,
    l'arma e le spell. È una copia: al giocatore non viene tolto niente. Appena la perde è
    più debole per 4 secondi: è il momento di colpirlo.
*   Sotto metà vita crea anche la copia debole di un secondo giocatore.

### Il Faro Spento

*   Cinque piani, dalle cisterne alla stanza della lampada: qui si sale.
*   Chi è al buio si vede solo entro 2,5 caselle, o se è del proprio gruppo. Il server non lo
    manda agli altri. Un braciere acceso mostra tutti entro 6 caselle, e chi lancia una
    spell, attacca o viene colpito si vede per 1,5 secondi. La luce attraversa i muri.
*   I bracieri sono 45, da 7 a 12 per piano. Si accendono in 1,5 secondi e si spengono in
    0,5, anche mentre si combatte: essere colpiti non interrompe. All'inizio su ogni piano è
    acceso solo quello dell'arrivo.
*   I nemici sono 93: la **falenina** attacca chi è in luce, il **guardiano cieco** sente chi
    cammina o combatte entro 8 caselle, lo **spegnitore** va a spegnere i bracieri.
*   La Falena vola al braciere acceso per ultimo e ignora chi è al buio. Senza luce vaga e
    recupera vita lentamente. Ogni tanto spegne i bracieri vicini con le ali, e a metà vita
    comincia a chiamare falenine.

### Vita e danni

Seguono la scala di [combattimento.md](combattimento.md#i-nemici): nemici piccoli e
maschere sono stati abbassati quanto i nemici dei campi, perché vengono sempre in gruppo. I
boss sono pensati per tre persone di tier 2, in circa due minuti. **Sono stime da provare**:
`balance.rs` non simula ancora questi scontri.

| | Vita | Danni | Attacco automatico |
|---|---|---|---|
| Larva di brace | 215 | 0,5 | 21 ogni 1,1 s |
| Sanguisuga | 350 | 0,5 | 22 ogni 1,4 s |
| Vescica ardente | 430 | 0,55 | 20 ogni 1,6 s |
| **Il Cuore** | 24000 | 1,0 | Nessuno |
| Maschera che colpisce (`masked_blade`), Spada | 570 | 0,45 | 22 ogni 1,0 s |
| Maschera che protegge (`masked_guard`), Spada | 740 | 0,4 | 17 ogni 1,2 s |
| Maschera che tira (`masked_archer`), Arco | 430 | 0,4 | 19 ogni 1,0 s |
| Maschera del fuoco (`masked_mage`), Bastone da mago | 430 | 0,4 | 17 ogni 1,1 s |
| Maschera che guarisce (`masked_healer`), Bastone da mago | 470 | 0,4 | 14 ogni 1,1 s |
| **Il Senza Volto** | 16000 | 0,8 | 60 ogni 1,1 s, o l'arma rubata |
| Riflesso | 450 | 0,4 | 45 ogni 1,2 s, o l'arma rubata |
| Falenina | 150 | 0,5 | 14 ogni 0,9 s |
| Guardiano cieco | 575 | 0,55 | 30 ogni 1,4 s |
| Spegnitore | 300 | 0,5 | 15 ogni 1,2 s |
| **La Falena** | 15000 | 1,0 | 65 ogni 1,5 s |

I danni delle spell vanno moltiplicati per la colonna "Danni".

| Spell e `key` | Danni |
|---|---|
| Balzo vorace `pounce` | 110 |
| Suzione `drain` | 5 colpi da 50, ognuno cura di 36 |
| Lingua vorace `grasp` | 80 |
| Bile ardente `bile` | 140 |
| Scoppio `rupture` | 450 |
| Battito di fuoco `heartbeat` | 600: uno si sopporta, due di fila no |
| Pioggia di braci `embers` | 3 cerchi da 160 |
| Taglio di specchio `mirror_cut` | 2 colpi da 130 |
| Passo nello specchio `mirror_step` | 110 |
| Maledizione vanitosa `vain_curse` | 5 colpi da 60 |
| Sbuffo di polvere `dust_puff` | 55 |
| Picchiata `swoop` | 260 |
| Polvere d'ali `wing_dust` | 4 colpi da 50 |
| Folata `gale` | 80 |
| Ali che spengono `snuffing_wings` | 140 |

Il Senza Volto copia tutte le spell dei giocatori, tranne Concentrazione, con cui resterebbe
solo fermo.

### Limiti misurabili

*   Con 10 copie occupate insieme e 20 persone sparse sui piani, 99 passi del server su 100
    restano entro gli 8 ms già fissati per l'arena, sul Mac M1. Lo misura `busy_dungeons`.
*   Quando una copia si chiude, sul server non resta niente di suo.

## Non-Goals

*   Mappe generate a caso.
*   Difficoltà che cambia in base a quante persone entrano.
*   Un programma per disegnare le mappe.
*   Classifiche e tempi record.
*   Ritrovare un dungeon lasciato a metà dopo un riavvio del server.

## Technical Plan

### Le copie stanno nella stessa mappa

Ogni copia ha un posto fisso sulla mappa del mondo, fuori dalla parte che si può
raggiungere a piedi, come già l'arena delle battaglie. Il posto si chiama `Slot`, e ogni suo
piano è uno `Storey`: un quadrato di 80 caselle, 44 in tutto, lontani tra loro. Così
movimento, combattimento, spell, nemici e oggetti a terra funzionano senza modifiche, e
due copie non si toccano perché sono lontane. Dai client una copia si nasconde con lo
stesso filtro che nasconde ciò che è lontano. I nemici di un piano senza giocatori, già al
loro posto e con la vita piena, non pensano.

```mermaid
flowchart LR
    A["Clic sul portale"] --> B["Order::Use"]
    B --> C["Using: 3 secondi"]
    C --> D["Used"]
    D --> E["Inside e Arriving: dentro la copia"]
    E --> I["Piano libero: scala e buco aperti"]
    I -->|"Way: 1 secondo"| E
    I --> F["Ultimo piano: muore il boss, cassa e uscita"]
    F --> G["Closing: la copia si chiude"]
    H["Caronte: Explore"] --> E
```

### Dove sta il codice

*   `crates/content/src/dungeons`: una scheda `#[dungeon]` per dungeon e una mappa `#[map]`
    per piano, elencate in `floors`. Una mappa sbagliata blocca la compilazione con un
    messaggio.
*   `crates/rules/src/dungeons`: `slots.rs` i posti e ciò che c'è in ogni mappa, `doors.rs`
    i clic, le attese e i passaggi, `floors.rs` le strade tra i piani e ciò che si apre,
    `copies.rs` la vita di una copia, poi un modulo per dungeon con ciò che fa il suo boss.
*   `crates/rules/tests/dungeon.rs`: le regole dei piani, e le misure di ogni mappa.
*   `crates/client/src/render/dungeons`: i disegni in comune e un modulo per dungeon.
*   `crates/client/src/ui/dungeon.rs`: il caricamento e la finestra di Caronte.
*   `tools/atlas/src/dungeons`: i disegni, un modulo per dungeon.

### Come si scrive una mappa

Ogni riga del disegno è una riga di caselle. Le colonne scendono verso destra sullo
schermo, le righe verso sinistra.

| Lettera | Casella |
|---|---|
| spazio | Niente |
| `.` `,` | I due pavimenti |
| `#` | Muro, che si unisce a quelli accanto |
| `1`–`5` | Arredo che blocca il passo |
| `6`–`9` | Arredo che si attraversa |
| `@` | Arrivo |
| `<` | Uscita nel primo piano, scala indietro negli altri |
| `>` | Scala avanti, in tutti i piani tranne l'ultimo |
| `O` `o` | Buco, e il punto in cui si cade nel piano dopo |
| `X` `Y` `Z` | Passaggi segreti: ogni lettera due volte nello stesso piano |
| `S` | Scorciatoia |
| `c` | Cassa piccola |
| `B` `C` `E` | Boss, cassa e uscita che compare alla fine, solo nell'ultimo piano |
| altre | Un nemico, scelto in `mobs` |

Per un dungeon che usa solo nemici e boss già esistenti bastano le mappe e la scheda, i
disegni e un modulo vuoto nelle regole. Il comportamento di un boss nuovo va scritto ogni
volta.

## Alternatives Considered

*   **Un server per ogni copia.** Le copie sarebbero separate del tutto, ma servirebbe
    passare i giocatori da un processo all'altro, con gruppo, inventario e salvataggio.
    Troppo per poche decine di persone.
*   **Una copia privata per gruppo.** Rifiutata dall'autore: il portale deve restare aperto,
    e chi lo attraversa deve poter incontrare un nemico.
*   **Un solo dungeon, con i nemici di oggi.** Rifiutata dall'autore, che ha chiesto tre
    dungeon con una regola propria ciascuno.
