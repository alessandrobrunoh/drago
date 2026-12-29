# Armi con le rune

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Un secondo tipo di arma, da provare accanto a quello di oggi. L'arma decide **come**
colpisce una spell: forma, distanza, mira, movimento e quante persone prende. Una runa
incastonata nell'arma decide **che cosa** fa: danno, cura, protezione, controllo o aiuto.

Le armi nuove hanno rami, forme e spell pensati da zero per scontri fino a 50 contro 50.
Sono 10 rami da 3 armi: le tre armi di un ramo hanno le stesse Q e W, e ognuna ha la sua E.
Le rune sono otto: Fire, Holy, Nature, Pietra, Arcane, Frost, Cursed e Shadow.

Un'arma appena creata non ha runa. Chi ne incastona una non può più toglierla da solo:
serve un NPC in città.

I due tipi di arma esistono insieme nello stesso gioco. Dopo le prove se ne tiene uno e
l'altro si cancella seguendo una lista di passi già scritta.

## The Problem

Oggi ogni arma ha le sue spell e un ruolo solo. Il Bastone sacro cura, la Mazza controlla,
l'Arco ferisce. Da qui nascono quattro limiti:

1.  **Ruolo e stile di gioco sono legati.** Chi vuole curare deve usare un'arma del ramo
    Sacro o Natura. Non può curare con una lancia.
2.  **Ogni arma nuova va scritta da capo.** Per 36 armi ci sono 134 spell da equilibrare
    una per una.
3.  **In uno scontro grande il ruolo si capisce solo dall'arma.** Con 12 rami e 36 armi
    bisogna ricordarsi che cosa fa ognuna.
4.  **Le spell sono pensate per pochi.** Quasi tutte fermano chi le lancia, quindi un gruppo
    che si ritira deve scegliere tra correre e combattere. Nessuna ha un limite di persone
    colpite, e niente è mai stato provato con più di 20 persone.

Separare forma ed effetto può risolverli, ma non è detto che il risultato sia più
divertente. Per questo il nuovo tipo si prova accanto a quello di oggi, senza toccarlo.

## Goals

**Arma e runa**

*   L'arma ha tre spell, su Q, W ed E. Di ognuna fissa mira, forma dell'area, distanza,
    tempo di lancio, movimento di chi la lancia e numero massimo di persone colpite. Nessuna
    runa può cambiare questi valori.
*   La runa decide l'effetto di tutte e tre le spell insieme, chi lo riceve (nemici o
    alleati) e come si vede.
*   Le tre armi di un ramo hanno in comune Q e W. La E è solo di quell'arma.
*   In ogni ramo si sceglie fra **due Q e quattro W**, non di più. Una delle W serve sempre a
    muoversi.
*   Ogni arma ha un solo posto per la runa, e ogni runa funziona su ogni arma.
*   Con qualunque runa, la Q ferisce almeno un po' i nemici. Così anche chi cura può
    abbattere un goblin da solo.

**Aggiungere contenuti**

*   Rune e rami si scrivono come le armi e le spell di oggi, con due attributi nuovi:
    `#[rune]` e `#[category]`. Vedi [Come si scrivono](#come-si-scrivono).
*   Una runa, un ramo o un'arma in più vuol dire un file in più, senza toccare gli altri.
*   **Nessun elenco del gioco ha un massimo che si possa raggiungere.** Oggi spell e oggetti
    si fermano a 256. Il nuovo limite è 65.536, e i salvataggi non cambiano perché contengono
    i nomi e non i numeri.

**Incastonare**

*   Un'arma si crea senza runa.
*   Il giocatore incastona una runa che possiede, dopo una conferma. Da quel momento la runa
    non si toglie e non si cambia, tranne che da un NPC in città.
*   La runa segue l'arma quando cambia proprietario. Il deposito, una morte o un riavvio del
    server non la staccano.

**Combattere in 50 contro 50**

*   L'arena di prova accetta fino a 50 persone per squadra. Oggi si ferma a 10.
*   Con 100 persone che combattono, il 99% dei passi del server dura meno di 8 millisecondi.
    È lo stesso limite che oggi vale per 20 persone.
*   Con 100 persone e le loro spell sullo schermo, il gioco tiene i 60 fotogrammi al secondo
    a 1920x1080 sul Mac M1.
*   Nessuno resta senza poter agire per più di 4 secondi su 10, e nessuno resta rallentato
    per più di 6 secondi su 10, qualunque sia il numero di avversari.
*   Le zone che durano, se vengono dalla stessa runa, non si sommano sulla stessa persona:
    conta la più forte. I colpi singoli invece si sommano, così colpire tutti insieme premia.

**Ritirarsi e inseguire come gruppo**

*   Cinque persone che fanno a turno tengono lontani cinque inseguitori di pari livello per
    almeno 20 secondi. Una persona sola, con la stessa arma, viene raggiunta prima di 10.
*   Chi insegue ha sempre una risposta: ogni ramo ha una W per muoversi.

**Sintonia**

*   Alcune spell rendono molto solo se un'altra le prepara. Un Clap lanciato da solo si
    schiva camminando; dopo che qualcuno ha radunato o fermato i nemici, li prende.
*   Radunare i nemici è **forte apposta**: un gruppo che lo fa bene ha un vantaggio netto su
    uno che non lo fa.
*   Tutti i Clap cadono dopo lo stesso tempo, così un gruppo può farli cadere insieme.

**Capire chi si ha davanti**

*   **Da lontano:** ogni runa ha un colore e un simbolo. Li portano l'arma e i segni a terra
    delle spell.
*   **A terra:** il bordo dice se scappare, l'interno dice la runa. Il bordo è rosso acceso
    solo se l'area è nemica e fa male.
*   **Da vicino:** cliccando una persona si vedono arma, runa e spell.

**Provare e scegliere**

*   Le armi di oggi non cambiano: stesse `key`, stessi valori, stesse spell.
*   Un personaggio può avere entrambi i tipi e passare dall'uno all'altro quando non
    combatte. Si possono affrontare in duello e in arena.
*   Chi prova trova armi e rune gratis da Oreste, come le armi di oggi.
*   Cancellare uno dei due tipi vuol dire togliere le sue cartelle e i punti di una lista.
    Dopo, il gioco si compila, i test passano e **nessun personaggio salvato resta chiuso
    fuori**.

## Non-Goals

*   **Decidere adesso quale tipo tenere.** Si decide giocando.
*   **Combattimenti 100 contro 100.** Le regole non devono impedirli, ma qui si misura fino a
    50 contro 50.
*   **Mettere 50 persone dalla stessa parte nel mondo aperto.** Oggi lì sono alleati solo i
    membri dello stesso gruppo, al massimo 5. Tutti gli altri si feriscono a vicenda. Serve
    un'alleanza più grande del gruppo, che è un lavoro a parte. Fino ad allora il 50 contro
    50 esiste solo in arena.
*   **Il full loot.** È in [loot.md](../../docs/designs/loot.md). Quando arriva, l'arma cade con
    la sua runa perché sono un oggetto solo.
*   **Rune su elmo, armatura e scarpe.** Restano le spell di oggi.
*   **Tier e potenziamenti delle rune.** Una runa è uguale per tutti.
*   **Dare le rune ai nemici.** I nemici usano le spell di oggi.

## Le rune

| Runa | Ruolo | In breve | Colore |
|---|---|---|---|
| **Fire** | Danno | Tanto danno subito | Arancione |
| **Holy** | Cura subito | Cura tanto in un colpo e toglie gli effetti negativi | Bianco caldo |
| **Nature** | Cura nel tempo | Cura poco alla volta, per diversi secondi | Verde |
| **Pietra** | Tank | Raduna, spinge e stordisce, protegge chi sta davanti | Marrone |
| **Arcane** | Supporto | Velocità, scudi, mana e danni in più agli alleati | Viola |
| **Frost** | Controllo da lontano | Rallenta e blocca i piedi, danno medio | Azzurro |
| **Cursed** | Logoramento | Danno nel tempo, e i nemici ricevono meno cure | Rosso scuro |
| **Shadow** | Agguato | Più danno a chi è solo, acceca e zittisce | Nero |

**Holy e Nature** non si sostituiscono. Holy salva chi sta per morire, ma va lanciata nel
momento giusto. Nature va lanciata prima: in totale cura di più e regge bene una ritirata,
ma contro un Clap arriva tardi.

**Cursed e Shadow** fanno male in modi opposti. Cursed consuma un gruppo intero e indebolisce
chi lo cura. Shadow punisce chi si allontana: un nemico è **solo** quando non ha alleati entro
3 caselle.

### Che cosa fa ogni runa

Ogni spell delle armi appartiene a una di sette **famiglie**. Una runa ha un effetto per
famiglia, non uno per spell: sono 56 effetti in tutto, invece di 720.

*   **Colpo:** una persona, o un proiettile.
*   **Fendente:** un'area che colpisce subito.
*   **Clap:** un'area grande che cade dopo un secondo di avviso.
*   **Zona:** un'area che resta a terra.
*   **Muro:** una linea che agisce su chi la attraversa.
*   **Aura:** un cerchio che segue una persona.
*   **Movimento:** chi lancia si sposta, e l'effetto scatta lungo la strada o all'arrivo.

**Chi aiuta gli alleati**

| Famiglia | Holy | Nature | Arcane |
|---|---|---|---|
| **Colpo** | Cura un alleato, oppure ferisce poco un nemico | Cura un alleato per 6 secondi, oppure ferisce poco un nemico | Scudo a un alleato, oppure ferisce poco un nemico e gli toglie un buff |
| **Fendente** | Cura gli alleati, ferisce poco i nemici | Cura gli alleati per 4 secondi, ferisce poco i nemici | Toglie i buff ai nemici, danno basso |
| **Clap** | Cura forte e toglie gli effetti negativi | Cura per 8 secondi, più di Holy in totale | Gli alleati fanno più danni per 4 secondi |
| **Zona** | Cura chi è dentro, uguale a ogni battito | Cura sempre di più chi ci resta | Gli alleati recuperano mana |
| **Muro** | Chi passa si cura subito | Chi passa si cura per 5 secondi | Chi passa corre |
| **Aura** | Cura gli alleati vicini | Cura gli alleati vicini, e per 3 secondi chi se ne allontana | Gli alleati vicini corrono |
| **Movimento** | Cura gli alleati, ferisce poco i nemici | Cura gli alleati per 4 secondi, ferisce poco i nemici | Gli alleati attorno alla partenza corrono, ferisce poco i nemici |

**Chi blocca e protegge**

| Famiglia | Pietra | Frost |
|---|---|---|
| **Colpo** | Danno basso, tira il nemico di 1 | Danno medio e rallenta |
| **Fendente** | Danno basso, spinge via di 2 | Danno medio e rallenta |
| **Clap** | Stordisce per 1 secondo | Blocca i piedi per 1,5 secondi |
| **Zona** | **Raduna:** tira i nemici verso il centro | Rallenta chi ci sta dentro |
| **Muro** | Respinge i nemici | Chi passa rallenta molto |
| **Aura** | Gli alleati vicini subiscono meno danni | Rallenta i nemici vicini |
| **Movimento** | Sbilancia i nemici, dà uno scudo a chi lancia | Lascia ghiaccio alla partenza, danno medio |

**Chi fa danno**

| Famiglia | Fire | Cursed | Shadow |
|---|---|---|---|
| **Colpo** | Danno alto e Bruciatura breve | Danno nel tempo, fino a 3 volte | Danno medio, molto alto se il nemico è solo |
| **Fendente** | Danno alto | Danno medio, −40% alle cure ricevute | Danno medio, acceca: chi è colpito fa meno danni |
| **Clap** | Il danno più alto del gioco | Maledizione: scoppia dopo 3 secondi se nessuno la toglie | Danno medio e silenzio per 1,5 secondi |
| **Zona** | Brucia chi ci sta dentro | Danno nel tempo e meno cure | Chi ci sta dentro è accecato |
| **Muro** | Chi passa si brucia | Chi passa perde gli scudi | Chi passa resta in silenzio per 1 secondo |
| **Aura** | Brucia chi si avvicina | Ruba vita ai nemici vicini | Acceca i nemici vicini |
| **Movimento** | Scoppio sui nemici | Danno nel tempo a chi viene colpito | Danno medio, molto alto se il nemico è solo |

Ogni runa può avere un'animazione sua per la stessa spell, purché riempia la stessa area e
duri lo stesso tempo. La E «Cataclisma» della Verga, per esempio, è sempre un cerchio di
raggio 4:

*   **Fire:** cade un meteorite.
*   **Holy:** scende una colonna di luce.
*   **Nature:** sboccia un prato.
*   **Pietra:** si alzano rocce.
*   **Arcane:** si apre un sigillo.
*   **Frost:** spuntano lastre di ghiaccio.
*   **Cursed:** una pozza di sangue ribolle e scoppia.
*   **Shadow:** escono mani nere.

### Come si scrivono

Oggi ogni arma ripete l'elenco delle sue Q e W. Con `#[category]` l'elenco sta una volta sola
nel ramo, e l'arma dice solo il ramo e la sua E. È uno schema, i nomi dei campi si decidono
nel piano tecnico:

```text
#[category(key = "spears", name = "Lance", q = [Stoccata, PassoEPunta],
           w = [Carica, AstaPiantata, Lancio, CampoDiAste])]
struct Spears

#[item(key = "pike", name = "Picca", category = Spears, e = Sfondamento, ...)]
struct Pike

#[rune(key = "frost", name = "Frost", color = ..., symbol = ...,
       strike = ..., slash = ..., clap = ..., zone = ..., wall = ..., aura = ..., motion = ...)]
struct Frost
```

Se a un ramo mancano spell, se ne ha più di due Q e quattro W, o se una runa dimentica una
famiglia, il gioco non si compila e dice che cosa manca.

## La sintonia

La sintonia sta nei tempi e nei posti, non in effetti speciali tra una runa e l'altra. Sono
quindi escluse le altre due idee: i segni da far scoppiare sulle persone e le zone che
reagiscono tra loro. In 50 contro 50 scatterebbero di continuo, senza bisogno di accordarsi.

### Il Clap

È il colpo di gruppo. Ha quattro regole, uguali per tutte le armi:

*   Cade **un secondo** dopo il segno a terra. Se dieci persone lo lanciano al via, cade nello
    stesso istante anche con armi diverse.
*   Prende fino a **20** persone. Le altre spell ne prendono molte meno.
*   È l'unica famiglia che fa **più effetto se prende tante persone**.
*   In un secondo si fanno 4 caselle a piedi, quindi chi è libero di muoversi può uscirne.

Il quarto punto è quello che obbliga a collaborare:

| Passo | Chi | Che cosa fa |
|---|---|---|
| 1. Raduna | Pietra con una Zona | Tira i nemici in un punto |
| 2. Ferma | Frost o Pietra con un Clap o un Muro | Non possono uscire |
| 3. Prepara | Cursed con un Fendente, Arcane con un Clap | Meno cure ai nemici, più danni agli alleati |
| 4. Clap | Fire, in tanti insieme | Il danno grosso |
| 5. Risposta | Holy e Arcane nemici | Curano, tolgono la maledizione, fanno correre fuori |
| 6. Contro la risposta | Shadow con un Clap | Zittisce chi sta per curare |

### Altre spell che si aiutano

| Prima | Poi | Risultato |
|---|---|---|
| «Recinto» del Battipalo con Pietra | Qualsiasi Clap | I nemici non escono dal cerchio |
| «Marcia» con Arcane | Cariche di Lance e Mazze | Tutto il gruppo arriva insieme |
| Muro con Frost | Archi che si ritirano | Chi insegue arriva a pochi alla volta |
| Muro con Frost | Pugnali con Shadow | Chi passa per primo resta solo e viene preso |
| «Marcia» con Nature | Archi che si ritirano | Il gruppo si cura mentre cammina |
| «Salto» dei Martelli con Pietra | «Mareggiata» con Fire | I nemici sbilanciati restano nel cono |

## I rami e le armi

I valori sono un punto di partenza da provare. Vale per tutte le tabelle:

*   Le distanze sono in caselle. «Max» è il numero massimo di persone colpite.
*   **Lancio:** «cammina» vuol dire al 70% della velocità, «fermo» che non ci si muove.
*   Le W di movimento si riusano dopo circa 14 secondi. Le **Q di movimento** spostano al
    massimo di 2 e si riusano dopo 4 secondi. Se si potessero ripetere come le altre, chi le
    ha correrebbe sempre più veloce di tutti.
*   **Nessuna distanza supera 9.** Con la visuale normale si vedono circa 7 caselle ai lati e
    8 sopra e sotto; allontanandola tutta, 9 e 10. Oltre, si verrebbe colpiti da chi non si
    vede.

| Ramo | Armi | Compito nel gruppo |
|---|---|---|
| **Lance** | Picca, Alabarda, Tridente | Aprire lo scontro |
| **Spade** | Sciabola, Stocco, Flamberga | Combattere nella mischia, adattarsi |
| **Martelli** | Maglio, Frantoio, Battipalo | Saltare dentro e chiudere i nemici |
| **Mazze** | Mazza chiodata, Flagello, Clava | Stare davanti e tenere il posto |
| **Pugnali** | Stiletto, Artigli, Falcetti | Prendere chi cura o resta solo |
| **Archi** | Arco lungo, Arco ricurvo, Arco doppio | Colpire mentre ci si ritira |
| **Balestre** | Arbalesta, Ripetitrice, Scorpione | Tenere una linea da fermi |
| **Staffe** | Verga, Scettro, Pastorale | Colpire grandi aree da lontano |
| **Strumenti** | Liuto, Tamburo, Corno | Muovere il gruppo |
| **Reliquie** | Campana muta, Lanterna cieca, Libro chiuso | Preparare il terreno con oggetti posati |

I nomi evitano quelli delle armi di oggi, perché durante la prova stanno nella stessa borsa.

### 1. Lance

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Stoccata** | Linea 4 × 1 | 3 | Cammina | Fendente |
| Q | **Passo e punta** | Avanza di 2, poi colpisce davanti | 2 | Cammina | Movimento |
| W | **Carica** | Scatto di 5, colpisce chi è sulla strada | 5 | Scatto | Movimento |
| W | **Asta piantata** | Muro largo 4 davanti, 3 secondi | 10 | Fermo | Muro |
| W | **Lancio** | Proiettile fino a 8, attraversa | 3 | Fermo | Colpo |
| W | **Campo di aste** | Cerchio a terra di raggio 2,5, fino a 5, 4 secondi | 10 | Fermo | Zona |
| E Picca | **Sfondamento** | Scatto di 7, all'arrivo cerchio di raggio 3 | 10 | Scatto | Movimento |
| E Alabarda | **Falciata** | Cerchio attorno a sé, raggio 4 | 20 | Fermo | Clap |
| E Tridente | **Tre correnti** | Tre linee affiancate, lunghe 7 | 9 | Fermo | Fendente |

### 2. Spade

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Taglio** | Cono 3 | 5 | Cammina | Fendente |
| Q | **Affondo** | Avanza di 2 sul bersaglio | 1 | Cammina | Movimento |
| W | **Fianco** | Scatto di 4 in ogni direzione | 5 | Scatto | Movimento |
| W | **Guardia** | Cerchio di raggio 2,5 che lo segue, 3 secondi | 5 | Cammina | Aura |
| W | **Onda** | Linea 6 × 2 | 8 | Fermo | Fendente |
| W | **Lama piantata** | Cerchio di raggio 2,5 dove si trova, 5 secondi | 8 | Fermo | Zona |
| E Sciabola | **Danza** | Tre scatti di 3, da usare entro 4 secondi | 3 per scatto | Scatto | Movimento |
| E Stocco | **Duello** | Una persona entro 3, tre colpi di fila | 1 | Cammina | Colpo |
| E Flamberga | **Mareggiata** | Cono largo, lungo 5 | 20 | Fermo | Clap |

### 3. Martelli

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Martellata** | Cerchio di raggio 1,5 davanti a sé | 4 | Fermo | Fendente |
| Q | **Spallata** | Avanza di 2 e colpisce il primo | 1 | Cammina | Movimento |
| W | **Salto** | Balzo di 5, all'arrivo cerchio di raggio 2,5 | 8 | Scatto | Movimento |
| W | **Crepa** | Linea 7 × 1,5 | 8 | Fermo | Fendente |
| W | **Terreno rotto** | Cerchio di raggio 3 dove si trova, 4 secondi | 10 | Fermo | Zona |
| W | **Argine** | Muro largo 5 davanti, 3 secondi | 10 | Fermo | Muro |
| E Maglio | **Terremoto** | Cerchio attorno a sé, raggio 5 | 20 | Fermo | Clap |
| E Frantoio | **Colpo solo** | Una persona entro 2, dopo un secondo | 1 | Fermo | Colpo |
| E Battipalo | **Recinto** | Anello di raggio 4, fino a 5 di distanza, 4 secondi | 15 | Fermo | Muro |

### 4. Mazze

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Botta** | Una persona entro 2 | 1 | Cammina | Colpo |
| Q | **Spazzata** | Cono 2,5 | 5 | Cammina | Fendente |
| W | **Avanzata** | Per 3 secondi va al 130%, colpisce chi tocca | 5 | Corre | Movimento |
| W | **Bastione** | Muro largo 6 davanti, 4 secondi | 10 | Fermo | Muro |
| W | **Presenza** | Cerchio di raggio 4 che lo segue, 5 secondi | 10 | Cammina | Aura |
| W | **Colpo a terra** | Cerchio attorno a sé, raggio 3 | 8 | Fermo | Fendente |
| E Mazza chiodata | **Valanga** | Corsa dritta di 8, larga 3 | 10 | Scatto | Movimento |
| E Flagello | **Vortice** | Cerchio di raggio 3 che lo segue, 4 secondi | 10 | Cammina | Aura |
| E Clava | **Frattura** | Cono stretto, lungo 6 | 20 | Fermo | Clap |

### 5. Pugnali

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Puntura** | Una persona entro 2 | 1 | Cammina | Colpo |
| Q | **Passo corto** | Attraversa il bersaglio, fino a 2 | 1 | Cammina | Movimento |
| W | **Passo cieco** | Teletrasporto di 5, all'arrivo cerchio di raggio 1,5 | 3 | Scatto | Movimento |
| W | **Lama volante** | Proiettile fino a 7 | 1 | Cammina | Colpo |
| W | **Doppio taglio** | Cono 2,5, due volte | 3 | Cammina | Fendente |
| W | **Polvere** | Cerchio a terra di raggio 2, fino a 4, 4 secondi | 5 | Cammina | Zona |
| E Stiletto | **Esecuzione** | Una persona entro 2, un colpo forte | 1 | Fermo | Colpo |
| E Artigli | **Caccia** | Compare dietro una persona entro 8, poi 3 secondi al 130% | 1 | Scatto | Movimento |
| E Falcetti | **Andata e ritorno** | Attraversa tutti per 6, dopo 2 secondi torna indietro | 8 | Scatto | Movimento |

### 6. Archi

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Freccia** | Proiettile fino a 8 | 1 | Cammina | Colpo |
| Q | **Tiro in corsa** | Salto di 2 di lato o indietro, freccia fino a 6 | 1 | Scatto | Movimento |
| W | **Salto indietro** | Indietro di 4, cerchio di raggio 2 dov'era | 5 | Scatto | Movimento |
| W | **Ventaglio** | Cinque frecce in un cono 6 | 5 | Cammina | Fendente |
| W | **Campo di frecce** | Cerchio a terra di raggio 2, fino a 8, 4 secondi | 10 | Fermo | Zona |
| W | **Freccia lunga** | Proiettile fino a 9, attraversa | 3 | Fermo | Colpo |
| E Arco lungo | **Trafitta** | Linea 9 × 1 | 8 | Cammina | Fendente |
| E Arco ricurvo | **Ritirata** | Per 5 secondi corre senza rallentare e tira al più vicino entro 7 | 1 per freccia | Corre | Colpo |
| E Arco doppio | **Cielo coperto** | Cerchio a terra di raggio 4, fino a 8 | 20 | Fermo | Clap |

### 7. Balestre

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Dardo pesante** | Proiettile fino a 9, attraversa | 2 | Fermo | Colpo |
| Q | **Dardo corto** | Proiettile fino a 6 | 1 | Cammina | Colpo |
| W | **Contraccolpo** | Cono 3 davanti, e lui vola indietro di 3 | 5 | Scatto | Movimento |
| W | **Trappola** | Cerchio di raggio 1,5 fino a 6, aspetta 8 secondi | 3 | Fermo | Zona |
| W | **Riparo** | Muro largo 4 davanti, 4 secondi | 10 | Fermo | Muro |
| W | **Scarica** | Cono 5 | 8 | Fermo | Fendente |
| E Arbalesta | **Assedio** | Linea 9 × 2 | 20 | Fermo | Clap |
| E Ripetitrice | **Raffica** | Cono 7 per 3 secondi, a metà velocità | 5 per battito | Cammina | Fendente |
| E Scorpione | **Rampino** | Proiettile fino a 9, poi vola dalla persona colpita | 1 | Scatto | Movimento |

### 8. Staffe

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Sfera** | Proiettile fino a 8, scoppia con raggio 1 | 3 | Fermo | Colpo |
| Q | **Scintilla** | Una persona entro 6 | 1 | Cammina | Colpo |
| W | **Balzo** | Teletrasporto di 5, all'arrivo cerchio di raggio 2 | 5 | Scatto | Movimento |
| W | **Cerchio** | Cerchio a terra di raggio 2,5, fino a 7, 5 secondi | 10 | Fermo | Zona |
| W | **Barriera** | Muro largo 6, fino a 6, 4 secondi | 10 | Fermo | Muro |
| W | **Alone** | Cerchio di raggio 3 che lo segue, 5 secondi | 8 | Cammina | Aura |
| E Verga | **Cataclisma** | Cerchio a terra di raggio 4, fino a 8 | 20 | Fermo | Clap |
| E Scettro | **Raggio** | Linea 8 × 1,5 per 3 secondi | 10 | Fermo | Fendente |
| E Pastorale | **Dominio** | Cerchio a terra di raggio 5, fino a 7, 6 secondi | 15 | Fermo | Zona |

### 9. Strumenti

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Nota** | Una persona entro 7 | 1 | Cammina | Colpo |
| Q | **Accordo** | Cono 4 | 5 | Cammina | Fendente |
| W | **Marcia** | Cerchio di raggio 4 che lo segue, 5 secondi, lui va al 120% | 10 | Corre | Aura |
| W | **Onda sonora** | Linea 7 × 2 | 8 | Cammina | Fendente |
| W | **Eco** | Cerchio a terra di raggio 3, fino a 6, 4 secondi | 8 | Cammina | Zona |
| W | **Sipario** | Muro largo 5, fino a 5, 4 secondi | 10 | Cammina | Muro |
| E Liuto | **Ballata** | Cerchio di raggio 6 che lo segue, 6 secondi | 15 | Cammina | Aura |
| E Tamburo | **Battito** | Cerchio attorno a sé, raggio 4 | 20 | Cammina | Clap |
| E Corno | **Scia** | Striscia larga 3 lasciata camminando per 5 secondi | 15 | Cammina | Zona |

### 10. Reliquie

| | Spell | Forma | Max | Lancio | Famiglia |
|---|---|---|---|---|---|
| Q | **Sussurro** | Una persona entro 7 | 1 | Cammina | Colpo |
| Q | **Eco vicino** | Cerchio attorno a sé, raggio 3 | 5 | Cammina | Fendente |
| W | **Ritorno** | Posa un oggetto, entro 6 secondi ci torna da massimo 8. Cerchio di raggio 2 | 5 | Scatto | Movimento |
| W | **Oggetto posato** | Cerchio di raggio 2,5, fino a 5, 6 secondi | 8 | Cammina | Zona |
| W | **Custode** | Cerchio di raggio 2,5 che segue un alleato entro 7, 4 secondi | 5 | Cammina | Aura |
| W | **Filo** | Muro da dove si trova a un punto, lungo fino a 8, 4 secondi | 10 | Fermo | Muro |
| E Campana muta | **Ultimo rintocco** | Cerchio a terra di raggio 4, fino a 6 | 20 | Cammina | Clap |
| E Lanterna cieca | **Notte** | Cerchio di raggio 4 che avanza di 1 al secondo, 5 secondi | 15 | Cammina | Zona |
| E Libro chiuso | **Pagina** | Una persona entro 8, poi salta su altre 4 vicine | 5 | Fermo | Colpo |

In tutto sono **30 armi e 90 spell**: 20 Q, 40 W e 30 E. Nove E su trenta sono Clap. I
Pugnali non ne hanno, perché il loro compito è isolare una persona.

### Come si ritira un gruppo

Tutti camminano a 4 caselle al secondo, quindi la distanza cambia solo per questi motivi:

*   **Fermarsi costa.** Una spell normale da fermo dura 0,35 secondi e fa perdere 1,4
    caselle. Una lenta, da un secondo, ne fa perdere 4.
*   **Lanciare camminando costa meno.** La stessa spell normale fa perdere circa 0,4 caselle.
    È il vantaggio di Archi, Strumenti e Reliquie.
*   **Rallentare chi insegue fa guadagnare.** Un −30% per 2 secondi vale 2,4 caselle.
*   **Le spell di movimento** valgono da 3 a 8 caselle, ma poi bisogna aspettare.

Una persona sola usa il suo salto e poi aspetta che torni pronto: in quel tempo viene
raggiunta. Cinque persone che fanno a turno coprono quell'attesa. La ritirata funziona quindi
solo se il gruppo si parla.

In 50 contro 50 una zona ne rallenta 10, gli altri 40 passano. Chi si ritira non ferma il
gruppo nemico, lo **allunga**: i primi arrivano senza gli altri, e lì conviene girarsi e fare
un Clap.

## Punti deboli

Sono i punti in cui le decisioni prese si scontrano tra loro o con il gioco di oggi.

1.  **È tanto per una prova.** Due Q e quattro W sono meno di oggi, che ne ha tre e cinque, ma
    restano trenta armi, novanta spell e otto rune. Vanno disegnate anche 30 icone d'arma, 8
    di runa e il modo di mostrare la runa sull'arma.
2.  **Una runa scritta una volta per famiglia può sembrare ripetitiva.** Fire sul Cerchio
    delle Staffe e sul Campo di frecce fa la stessa cosa. La differenza sta tutta nella forma.
    Le E che ne soffrono possono avere un effetto scritto apposta, ma ogni eccezione è una
    spell in più da equilibrare.
3.  **Venti Clap insieme uccidono chiunque.** La regola di oggi riduce il danno al massimo del
    30%. Va deciso quanti Clap con Fire servono per abbattere una persona a vita piena.
4.  **Radunare è la mossa più forte, per scelta.** Ne segue che ogni gruppo grande avrà almeno
    una runa Pietra. Resta solo la regola di oggi, uguale per tutti gli spostamenti: chi viene
    tirato più volte di fila si sposta sempre meno, poi per un po' è immune. Senza, dieci
    Pietre terrebbero un nemico fermo per tutto lo scontro.
5.  **I rallentamenti oggi non hanno un freno.** Stordire e bloccare durano meno se ripetuti,
    rallentare no. Il limite di 6 secondi su 10 richiede una regola nuova, da applicare senza
    cambiare le armi di oggi.
6.  **Holy, Nature e Arcane da soli uccidono piano.** La Q ferisce poco. Se un duello con queste rune
    non finisce mai, nessuno le porta nel mondo aperto.
7.  **Alcune coppie saranno scarse.** Holy sui Pugnali cura un alleato alla volta stando in
    prima linea. «Ogni runa su ogni arma» vuol dire che si può fare, non che convenga.
8.  **I colori dicono già altro.** Oggi un'area nemica che fa male è tutta rossa, e rosso e
    blu sono anche i colori delle squadre. Il rosso di Cursed può quindi sembrare un pericolo
    anche quando è di un alleato. Il rosso scuro all'interno e il rosso acceso solo sul bordo
    li separano, ma va provato in una mischia. Il nero di Shadow, invece, si perde sui terreni
    scuri: gli serve un contorno chiaro. Otto colori sono tanti, e da soli non bastano a chi
    li distingue male: per questo c'è anche il simbolo.
9.  **«Niente cambi prima dello scontro» si aggira portando due armi.** La runa non si cambia,
    ma l'arma sì: oggi il cambio è vietato solo mentre si combatte. Con il full loot chi porta
    due armi rischia di perderle entrambe. Se basta come freno, non serve altro.
10. **Chi vince trova spesso la runa sbagliata.** L'arma presa a un nemico serve solo a chi
    vuole quel ruolo. Il prezzo dell'NPC decide quanto vale un bottino: troppo basso e la runa
    non è più una scelta, troppo alto e le armi prese si buttano.
11. **Il limite di 256 va tolto per primo.** Le spell sono già 204, e novanta in più non ci
    stanno. È una modifica piccola, ma chi gioca deve avere la stessa versione del server,
    come per ogni aggiornamento.
12. **Cancellare le armi di oggi non è solo togliere una cartella.** Una ventina delle loro
    spell le usano anche goblin, drago, sciamano e maschere. Inoltre il server rifiuta
    l'accesso a chi possiede un oggetto che non esiste più. Prima di cancellare bisogna
    spostare quelle spell e convertire gli oggetti salvati.
13. **Il 50 contro 50 si proverà con persone finte.** Misurano il server e i numeri, non se
    ci si diverte. Per quello servono persone vere, anche solo in 5 contro 5 o 10 contro 10.

## Open Questions

*   **Le armi di oggi restano durante la prova?** L'autore ha scritto «2 Q e 4 W, così togliamo
    tutto». Può voler dire due cose, e cambia tutto il piano.
    *   **Restano.** I due tipi convivono, si confrontano e poi se ne cancella uno. Costa tenere
        due sistemi insieme. Non funziona se nessuno usa più le armi vecchie: il lavoro per
        farle convivere è sprecato.
    *   **Si tolgono subito.** C'è un sistema solo, più semplice da scrivere. Le armi salvate si
        convertono e le spell dei nemici si spostano prima di cominciare. Non funziona se il
        tipo nuovo non piace: per tornare indietro bisogna ripristinare codice e salvataggi.
*   **Quanto si scrive prima della prima prova?** Tutti i 10 rami, quattro rami completi, o
    dieci rami con un'arma ciascuno.
*   **Che cosa fa un'arma senza runa?** Solo l'attacco automatico, oppure anche spell deboli.
*   **Che cosa fa l'NPC?** Può restituire la vecchia runa o distruggerla, e può costare Gold o
    materiali. I Gold sono ancora in lavorazione.
*   **Come si ottengono le rune?** Creandole, dai nemici, dal drago o dai dungeon.

## Critical User Journeys (CUJs)

### CUJ 1: La prima arma con la runa

*   **Given**: Anna è da Oreste, in città, con una borsa vuota.
*   **When**: Crea una Verga e una runa Holy. Trascina la runa sull'arma e conferma.
*   **Then**: La runa sparisce dalla borsa. L'arma prende il colore di Holy, e la sua scheda
    mostra tre spell che curano.

### CUJ 2: La stessa arma, due ruoli

*   **Given**: Anna e Bruno hanno una Verga. Quella di Anna ha Holy, quella di Bruno ha Fire.
*   **When**: Lanciano entrambi Cataclisma nello stesso punto.
*   **Then**: I due cerchi hanno la stessa misura e cadono dopo un secondo. Quello di Bruno è
    un meteorite che ferisce i nemici, quello di Anna cura gli alleati. Colore e simbolo sono
    diversi già sul segno a terra.

### CUJ 3: Un ripensamento

*   **Given**: Bruno ha incastonato Fire e ora vuole Frost.
*   **When**: Trascina Frost sull'arma mentre è fuori città.
*   **Then**: Il gioco rifiuta e spiega che serve l'NPC. Frost resta nella borsa.

### CUJ 4: Capire chi si ha davanti

*   **Given**: Cinque persone affrontano altre cinque.
*   **When**: Anna guarda il gruppo nemico, poi clicca una persona.
*   **Then**: Dal colore e dal simbolo dell'arma riconosce chi cura prima di cliccare. Dopo il
    clic legge arma, runa e spell.

### CUJ 5: Un Clap riuscito e uno sprecato

*   **Given**: Un gruppo ha un Pastorale con Pietra, una Mazza con Frost e tre Verghe con Fire.
*   **When**: La prima volta le tre Verghe lanciano subito. La seconda aspettano che Dominio
    raduni i nemici e che Bastione chiuda l'uscita, poi lanciano insieme.
*   **Then**: La prima volta quasi tutti i nemici escono camminando. La seconda i tre
    Cataclismi cadono nello stesso istante su chi è rimasto dentro.

### CUJ 6: Una ritirata di gruppo

*   **Given**: Cinque persone si ritirano in campo aperto, inseguite da cinque. Hanno due Archi,
    una Mazza, un Corno e una Reliquia, con rune diverse.
*   **When**: Fanno a turno: uno alza il muro, uno lascia la scia, uno salta indietro. Gli altri
    colpiscono camminando.
*   **Then**: Restano fuori portata per almeno 20 secondi. Se lanciano tutto insieme, dopo pochi
    secondi non hanno più niente e la Carica delle Lance nemiche li raggiunge.

### CUJ 7: Cinquanta contro cinquanta

*   **Given**: Cento persone, vere o finte, sono in arena con armi e rune miste.
*   **When**: I due gruppi si scontrano nello stesso punto.
*   **Then**: Server e gioco restano nei limiti misurabili. Una persona nel mezzo vede quali aree
    sono nemiche, e nessuno resta rallentato o bloccato oltre i limiti.

### CUJ 8: Confrontare i due tipi

*   **Given**: Anna ha un Bastone sacro di oggi e una Verga con Holy, dello stesso tier.
*   **When**: Gioca una battaglia in arena con il primo e una con la seconda.
*   **Then**: Entrambe funzionano nella stessa arena, contro avversari con armi di tutti e due i
    tipi.

### CUJ 9: Cancellare il tipo che ha perso

*   **Given**: L'autore ha scelto. Alcuni personaggi hanno ancora armi del tipo da togliere,
    nella borsa, in mano e nel deposito.
*   **When**: Segue la lista di cancellazione e riavvia il server.
*   **Then**: Il gioco si compila e i test passano. Tutti i personaggi riescono a entrare, e al
    posto delle armi tolte trovano ciò che la lista prevede. I nemici combattono come prima.
