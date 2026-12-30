# Armi con le rune

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Un secondo tipo di arma, da provare accanto a quello di oggi. L'arma decide **come**
colpisce una spell: forma, distanza, mira, movimento e quante persone prende. Una runa
incastonata nell'arma decide **che cosa** fa: danno, protezione o cura.

Si comincia in piccolo: **3 rami** (Spade, Archi, Staffe da mago), **2 armi per ramo** e
**3 rune** (Fire, Pietra, Holy). Sono 24 spell, ognuna pensata con tutte e tre le rune.
Rami e rune in più arrivano dopo, quando queste funzionano.

Un'arma appena creata non ha runa. Chi ne incastona una non può più cambiarla da solo: serve
**Selce**, un NPC nuovo in città, che distrugge quella vecchia e si fa pagare in Gold.

Ogni oggetto creato ha una **rarità**, che cambia di poco le sue statistiche. Armi e armature si
**consumano** usandole: un'arma troppo consumata perde la runa, e alla fine non si può più usare.

I due tipi di arma esistono insieme nello stesso gioco. Dopo le prove se ne tiene uno e
l'altro si cancella seguendo una lista di passi già scritta.

## The Problem

Oggi ogni arma ha le sue spell e un ruolo solo. Il Bastone sacro cura, la Mazza controlla,
l'Arco ferisce. Da qui nascono quattro limiti:

1.  **Ruolo e stile di gioco sono legati.** Chi vuole curare deve usare un'arma del ramo
    Sacro o Natura. Non può curare con una spada.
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
    tempo di lancio, movimento di chi la lancia, attesa, mana e numero massimo di persone
    colpite. Nessuna runa può cambiare questi valori.
*   La runa decide l'effetto di tutte e tre le spell insieme, chi lo riceve (nemici o
    alleati) e come si vede.
*   Una spell può avere una **parte fissa**, uguale con ogni runa. La usano due E: Mareggiata
    raduna sempre i nemici, Morsa li stordisce sempre.
*   Le due armi di un ramo hanno in comune Q e W. La E è solo di quell'arma.
*   In ogni ramo si sceglie fra due Q e quattro W. Una Q o una W serve sempre a muoversi.
*   Ogni arma ha un solo posto per la runa, e ogni runa funziona su ogni arma.
*   Con qualunque runa, la Q ferisce i nemici. Così anche chi cura può abbattere un goblin da
    solo.

**Aggiungere contenuti**

*   Rune e rami si scrivono come le armi e le spell di oggi, con due attributi nuovi:
    `#[rune]` e `#[category]`. Vedi [Come si scrivono](#come-si-scrivono).
*   **Nessun elenco del gioco ha un massimo che si possa raggiungere.** Oggi spell e oggetti
    si fermano a 256. Il nuovo limite è 65.536, e i salvataggi non cambiano perché contengono
    i nomi e non i numeri.

**Incastonare**

*   Un'arma si crea senza runa. Le sue spell funzionano già, ma fanno solo pochi danni: con una runa
    qualsiasi sono sempre migliori.
*   Le rune si comprano in Gold da **Agata**, un NPC nuovo in città.
*   Il giocatore incastona una runa che possiede, dopo una conferma. Da quel momento la runa
    non si toglie e non si cambia, tranne che da Selce, in città.
*   Selce mette una runa nuova al posto della vecchia, che viene **distrutta**. Lo dice prima della
    conferma. Nessuno può recuperare una runa da un'arma.
*   Selce si paga **solo in Gold**. Non chiede materiali.
*   La runa segue l'arma quando cambia proprietario. Il deposito, una morte o un riavvio del
    server non la staccano.

**Rarità e durabilità**

*   Un oggetto creato riceve una rarità a caso: Normal, Good, Outstanding, Excellent o Masterpiece.
    Il bordo dell'icona la dice ovunque l'oggetto compaia.
*   Un Masterpiece vale quasi quanto un Normal del tier dopo, ma **mai uguale o di più**.
*   La durabilità scende piano, solo usando l'oggetto, e non va mai sotto l'1%.
*   Sotto il **15%** la runa si rompe. Si vede ancora, ma l'arma funziona come se non l'avesse mai
    avuta, finché la runa non viene sostituita.
*   All'**1%** l'arma non si può più usare: né attacco automatico, né spell, né statistiche.
*   Un riparatore in città riporta l'oggetto al 100% per dei Gold, più una fee. **Una runa distrutta resta distrutta**: va comunque
    sostituita.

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
*   Tre Cataclismi Fire insieme non abbattono una persona a vita piena con addosso il cuoio.
    Quattro sì.

**Sintonia, ritirata e inseguimento**

*   Un **Clap** è una spell che raduna i nemici in un punto, come un buco nero. Da solo fa
    pochi danni: serve a far rendere le spell ad area dei compagni.
*   Radunare i nemici è **forte apposta**: un gruppo che lo fa bene ha un vantaggio netto.
*   Cinque persone che fanno a turno tengono lontani cinque inseguitori di pari livello per
    almeno 20 secondi. Una persona sola, con la stessa arma, viene raggiunta prima di 10.

**Difendersi**

*   Ogni E delle armi nuove ha almeno due risposte fra elmo, armatura e scarpe. Ogni pezzo offre
    tre spell, invece di cinque.
*   La difesa premia chi la usa al momento giusto. Nessuno può essere protetto contro ogni Clap:
    le spell che annullano Mareggiata o Morsa tornano pronte dopo almeno 30 secondi.
*   Vita, scudo e difese sono tre cose diverse, e ognuna ha chi la batte. Lo scudo non è aiutato
    dalle difese, quindi vale meno della stessa quantità di vita.
*   Ogni controllo ha almeno una spell delle armature che ne rende immuni.

**Capire chi si ha davanti**

*   **Da lontano:** ogni runa ha una forma, un colore e un simbolo. Li portano l'arma e i segni a
    terra delle spell. Chi non distingue i colori riconosce la runa dalla forma.
*   **A terra:** il bordo dice se scappare, l'interno dice la runa. Il bordo è rosso acceso
    solo se l'area è nemica e fa male.
*   **Da vicino:** ispezionando una persona si apre una finestra al centro, con il suo
    equipaggiamento. La runa si riconosce subito, senza aprire altro. Un bottone sul bordo sinistro
    mostra le sue spell.

**Provare e scegliere**

*   Le armi di oggi non cambiano: stesse `key`, stessi valori, stesse spell. Cambiano per tutti,
    nemici compresi, la regola degli scudi e le spell delle armature: due armi che si affrontano
    devono seguire le stesse regole.
*   Un personaggio può avere entrambi i tipi e passare dall'uno all'altro quando non
    combatte. Si possono affrontare in duello e in arena.
*   Chi prova trova le armi gratis da Oreste, come quelle di oggi. Le rune si comprano anche durante
    le prove.
*   Cancellare uno dei due tipi vuol dire togliere le sue cartelle e i punti di una lista.
    Dopo, il gioco si compila, i test passano e **nessun personaggio salvato resta chiuso
    fuori**.

## Non-Goals

*   **Gli altri rami e le altre rune.** Lance, Martelli, Mazze, Pugnali, Balestre, Strumenti e
    Reliquie, con Nature, Arcane, Frost, Cursed e Shadow, sono conservati in
    [design_draft_rune_completo.md](design_draft_rune_completo.md). Si riprendono uno alla
    volta.
*   **Decidere adesso quale tipo tenere.** Si decide giocando.
*   **Combattimenti 100 contro 100.** Le regole non devono impedirli, ma qui si misura fino a
    50 contro 50.
*   **Mettere 50 persone dalla stessa parte nel mondo aperto.** Oggi lì sono alleati solo i
    membri dello stesso gruppo, al massimo 5. Serve un'alleanza più grande, che è un lavoro a
    parte. Fino ad allora il 50 contro 50 esiste solo in arena.
*   **Il full loot.** È in [loot.md](../../docs/designs/loot.md). Quando arriva, l'arma cade con
    la sua runa perché sono un oggetto solo.
*   **Rune su elmo, armatura e scarpe.** Le loro spell cambiano, ma fanno la stessa cosa con
    qualunque runa.
*   **Tier, rarità e potenziamenti delle rune.** Una runa è uguale per tutti. Le armi hanno invece
    tre tier, come quelle di oggi, e la rarità.
*   **Finire a terra invece di morire.** Non riguarda le armi, quindi ha una bozza sua:
    [design_draft_ko.md](design_draft_ko.md).
*   **Creare le rune, o trovarle dai nemici.** Per ora si comprano e basta.
*   **Dare le rune ai nemici.** I nemici usano le spell di oggi.

## Le rune

| Runa | Ruolo | In breve | Forma e simbolo | Colore |
|---|---|---|---|---|
| **Fire** | Danno | Tanto danno subito, e Bruciatura | Rombo con una fiamma | Arancione e rosso |
| **Pietra** | Tank e controllo | Raduna, ferma e rallenta i nemici, protegge gli alleati | Quadrato con una montagna | Marrone, contorno sabbia |
| **Holy** | Cura | Cura gli alleati, ferisce poco i nemici | Cerchio con un sole | Oro chiaro |

Le tre rune si rispondono a vicenda: Pietra prepara il colpo di Fire, Holy lo annulla se
arriva in tempo, Fire stanca chi cura.

![Le tre rune: intera, distrutta, dietro l'arma e a terra](design_draft_immagini/rune.png)

La stessa forma si ripete in quattro posti, così se ne impara una sola:

*   **L'icona**, nella borsa e sull'angolo dell'arma.
*   **Distrutta:** grigia, spaccata, con un pezzo che manca. La forma resta riconoscibile.
*   **Il sigillo**, grande, dietro l'arma nelle finestre.
*   **A terra:** il simbolo al centro dell'area. Il bordo dice un'altra cosa: rosso se l'area è nemica
    e fa male, verde se aiuta.

## Le armi

| Ramo | Arma | E | Per chi |
|---|---|---|---|
| **Spade** | Sciabola | Danza | Vuole muoversi molto e scegliere chi colpire |
| | Flamberga | Mareggiata (Clap) | Vuole radunare i nemici per il gruppo |
| **Archi** | Arco ricurvo | Freccia del drago | Vuole un colpo solo, che trapassa tutti |
| | Arco lungo | Frecce dal cielo | Vuole tenere una zona sotto tiro |
| **Staffe** | Pastorale | Morsa | Vuole bloccare i nemici al momento giusto |
| | Verga | Cataclisma | Vuole coprire una striscia di terreno, scegliendo dove e verso dove |

## Regole comuni

*   Le distanze sono in caselle. **Max** è il numero massimo di persone colpite.
*   **Camminando** vuol dire al 70% della velocità. **Fermo** vuol dire che non ci si muove
    durante il lancio.
*   La vita di riferimento è 1.180: un giocatore di tier 1 vestito di cuoio.
*   Le Q normali si ripetono ogni 1,2 secondi e non costano mana, tranne quando curano: 4.
*   Le **Q di movimento** si ripetono ogni 4 secondi. Chi le sceglie rinuncia a circa metà dei
    danni della Q. Se si potessero ripetere come le altre, chi le ha correrebbe sempre più
    veloce di tutti.
*   Nessuna distanza supera 9, tranne Cataclisma che arriva a 12. Con la visuale normale si
    vedono circa 7 caselle ai lati e 8 sopra e sotto. Oltre, si verrebbe colpiti da chi non si
    vede.
*   Una spell con Holy che può toccare sia alleati sia nemici cura i primi e ferisce i secondi.
*   Le E ad area fanno più effetto se prendono tante persone: +5% per ognuna dalla terza in
    poi, fino a +25%. Oggi vale per tutte le spell, nelle armi nuove solo per le E. Fa eccezione
    Freccia del drago, che ha una regola sua.

Gli effetti con un nome sono quelli che il gioco ha già:

| Effetto | Che cosa fa |
|---|---|
| Bruciatura | 6 danni al secondo per 4 secondi, fino a 3 volte |
| Rallentato | −30% alla velocità |
| Sbilanciato | −35% alla velocità per 2,5 secondi |
| Radici | Non può camminare |
| Difesa spezzata | Difese dimezzate e +15% ai danni subiti |
| Ferita aperta | −40% alle cure ricevute |
| Benedetto | +20% alle cure ricevute |
| In scia | +40% alla velocità |

### Vita, scudo, difese e penetrazione

Un colpo incontra tre cose, in quest'ordine:

| | Che cos'è | Chi la batte |
|---|---|---|
| **1. Scudo** | Vita in prestito, per pochi secondi. Assorbe il colpo **pieno**: né le difese né le spell che riducono i danni lo aiutano | Qualsiasi danno, e Ruggito che lo toglie |
| **2. Difese** | Fisica e magica. Riducono in percentuale ciò che ha superato lo scudo | Penetrazione e Difesa spezzata |
| **3. Vita** | Perde quello che resta. Si recupera con le cure | Ferita aperta, che riduce le cure |

```text
colpo pieno = valore della spell x danni di chi colpisce x regole fra giocatori
allo scudo  = tutto quello che lo scudo può fermare
alla vita   = il resto x (1 + cambi al danno subito) x 100 / (100 + difesa rimasta)

difesa rimasta = difesa x (1 + cambi alla difesa) x (1 - penetrazione)
```

Oggi è il contrario: prima la difesa riduce il colpo, poi lo scudo assorbe il resto. Quindi oggi
uno scudo vale di più addosso a chi ha le piastre. Un colpo da 300 su uno Scudo da 100:

| Difesa di chi lo riceve | Vita persa oggi | Vita persa dopo |
|---|---|---|
| 0 | 200 | 200 |
| 50 | 100 | 133 |
| 100 | 50 | 100 |

Uno Scudo da 100 vale quindi meno di 100 punti di vita, tranne per chi non ha difese. Rallentamenti
e stordimenti passano attraverso lo scudo, come oggi.

**Penetrazione** è una statistica nuova dell'arma: la parte di difesa che i suoi colpi ignorano,
fisica o magica. Serve contro le piastre e non fa niente contro gli scudi. Vale solo per chi porta
l'arma, mentre Difesa spezzata aiuta tutto il gruppo.

| Arma | Penetrazione, tier 1 / 2 / 3 | Perché |
|---|---|---|
| Sciabola, Arco ricurvo | 10% / 15% / 20% | Le loro E puntano poche persone |
| Flamberga, Arco lungo, Pastorale, Verga | 0 | Le loro E ne prendono già molte |

### I controlli

Un **controllo** è un effetto che toglie al bersaglio qualcosa di ciò che può fare. Sono cinque, e
ognuno ha chi lo annulla:

| Controllo | Che cosa toglie | Chi rende immuni |
|---|---|---|
| **Rallentare** | Velocità | Cerchio di protezione, Passo pesante, Fischio |
| **Radici** | Camminare e saltare | Cerchio di protezione, Purificazione |
| **Silenzio** | Lanciare spell | Cerchio di protezione, Purificazione, Visiera calata |
| **Stordire** | Tutto | Cerchio di protezione, Purificazione, Visiera calata |
| **Spostare** | La posizione: respingere, tirare, radunare | Cerchio di protezione, Purificazione, Passo pesante |

Essere immuni a un controllo non ripara dai danni.

### Il Clap

È un compressore: tira tutti i nemici di un'area in un punto solo. Ce ne sono due, uno grande
e uno piccolo:

*   **Mareggiata**, la E della Flamberga: grande, da vicino, con ogni runa.
*   **Cerchio** delle Staffe, solo con la runa Pietra: piccolo, da lontano, più spesso.

Chi viene tirato più volte in 15 secondi si sposta sempre meno: tutto, poi metà, poi un quarto,
poi niente. È la regola di oggi. Due Flamberghe devono quindi alternarsi: lanciate insieme
sprecano la seconda.

## Spade

Combattono nella mischia. Attacco automatico a 2 caselle, ogni secondo.

### Q · Taglio

Cono in avanti, lungo 3, di 90°. Max 5. Camminando.

**Perché:** è il colpo di sempre, da dare a chi si ha davanti. Più nemici ci sono, più rende.

| Fire | Pietra | Holy |
|---|---|---|
| 70 danni e Bruciatura | 60 danni. Dà uno Scudo di 12 per ogni nemico colpito, per 2 secondi | 55 danni ai nemici. Cura gli alleati di 14 e chi lancia di 10 |

### Q · Affondo (movimento)

Fendente che avanza di 2 verso il mouse, poi colpisce un cono lungo 2,5, di 90°. Max 3. Ogni 4
secondi. Avanza sempre, anche se davanti non c'è nessuno.

**Perché:** serve a non perdere chi scappa, o a spostarsi di poco senza spendere una W.

| Fire | Pietra | Holy |
|---|---|---|
| 120 danni, 40 in più a chi sta già bruciando | 90 danni e Sbilanciato | Cura gli alleati di 40, ferisce i nemici di 80 |

### W · Fianco (movimento)

Scatto di 4 in ogni direzione, attraversa le persone. Max 5. 20 mana, ogni 14 secondi.

**Perché:** entra, esce o cambia lato. È l'unica W delle Spade che fa uscire da
un'area.

| Fire | Pietra | Holy |
|---|---|---|
| 110 danni e Bruciatura a chi attraversa | 70 danni e Sbilanciato a chi attraversa. Scudo di 60 per 3 secondi | Gli alleati attraversati recuperano 60 e vanno In scia per 2 secondi |

### W · Furore

Chi lancia si potenzia per 6 secondi. Agisce solo su di sé. Parte subito, senza fermarsi. 25
mana, ogni 18 secondi.

**Perché:** da sola non colpisce nessuno. Rende per chi riesce a restare addosso ai nemici e a
usare la Q più volte prima che finisca.

| Fire | Pietra | Holy |
|---|---|---|
| +30% ai danni di Q e attacco automatico | Subisce −35% di danni e nessuno può spostarlo | Le cure della Q raddoppiano, e ogni attacco automatico cura di 15 chi lancia |

### W · Onda

Un colpo di spada che manda avanti una lama d'aria: linea lunga 6 e larga 2, subito. Attraversa
tutti. Max 8. Fermo. 25 mana, ogni 12 secondi.

**Perché:** è il modo delle Spade di arrivare lontano, su chi si ritira o sulla propria fila.

| Fire | Pietra | Holy |
|---|---|---|
| 170 danni | 100 danni e spinge via di 2,5 | Cura gli alleati di 75, ferisce i nemici di 60 |

### W · Fendente dall'alto

Alza la spada e la cala davanti a sé dopo mezzo secondo: linea lunga 3,5 e larga 1,5. Max 3.
Fermo. 25 mana, ogni 12 secondi.

**Perché:** è la W più forte su poche persone, ma si vede arrivare. Onda è il contrario: più
lontana, più persone, meno forte.

| Fire | Pietra | Holy |
|---|---|---|
| 230 danni e Bruciatura | 120 danni e stordisce per 0,8 secondi | Cura gli alleati di 110, ferisce i nemici di 80 |

### E · Danza (Sciabola)

**Si può rilanciare:** fino a 3 scatti di 3, uno per ogni volta che si preme E entro 4 secondi
dal primo. Max 3 persone per scatto. 15 mana per scatto.

L'attesa cresce con gli scatti usati: **14 secondi** con uno, **22** con due, **30** con tre.
Parte dall'ultimo scatto, o quando scadono i 4 secondi.

**Perché:** chi la usa sceglie tre volte dove andare, e ogni volta decide se conviene. Può
entrare, colpire e uscire, oppure fermarsi al primo scatto e riaverla presto.

| Fire | Pietra | Holy |
|---|---|---|
| 130 danni per scatto, fino a 390 sulla stessa persona | 70 danni e Scudo di 60 per scatto. Il terzo stordisce per 1 secondo | Ogni scatto cura di 80 gli alleati attraversati e toglie loro un effetto negativo |

### E · Mareggiata (Flamberga)

**Clap.** Cono in avanti, lungo 5, di 120°. Max 20. Fermo per mezzo secondo. 50 mana, ogni 35
secondi.

**Parte fissa, con ogni runa:** la spada risucchia tutti i nemici del cono in un punto, 2
caselle davanti a chi lancia. Ci arrivano in 0,3 secondi. Poi scatta l'effetto della runa.

**Perché:** mette i nemici uno sull'altro, così le spell dei compagni li prendono tutti. Chi la
usa deve entrare nella mischia, e da solo ci guadagna poco.

| Fire | Pietra | Holy |
|---|---|---|
| 240 danni e Bruciatura | 100 danni e Radici per 1 secondo: restano nel mucchio | Ferisce i nemici di 60, cura di 160 gli alleati nel cono |

## Archi

Colpiscono camminando. Attacco automatico a 8 caselle, ogni secondo.

Le spell segnate **[freccia]** contano come frecce, e così l'attacco automatico. Frecce
esplosive potenzia tutto ciò che è una freccia.

### Q · Freccia [freccia]

Proiettile fino a 8. **Attraversa** tutti quelli che incontra. Max 4. Camminando.

**Perché:** permette di combattere mentre ci si sposta, e premia chi trova più persone in fila.
Con Holy la stessa freccia cura i compagni e ferisce i nemici che stanno dietro.

| Fire | Pietra | Holy |
|---|---|---|
| 50 danni e Bruciatura | 45 danni. I nemici fanno −15% di danni per 2 secondi | Cura gli alleati di 16, ferisce i nemici di 50 |

### Q · Tiro in corsa (movimento) [freccia]

Salto di 2 di lato o indietro, e freccia fino a 6. Si ferma sulla prima persona. Max 1. Ogni 4
secondi.

**Perché:** schiva un colpo senza spendere la W. Va solo indietro o di lato, quindi non serve
a inseguire.

| Fire | Pietra | Holy |
|---|---|---|
| 110 danni e Bruciatura | 80 danni e Rallentato per 1,5 secondi | Cura un alleato di 45, oppure fa 80 danni a un nemico |

### W · Salto indietro (movimento)

Indietro di 4, e colpisce un cerchio di raggio 2 nel punto lasciato. Max 5. 20 mana, ogni 14
secondi.

**Perché:** punisce chi è arrivato addosso. Con Holy lascia una cura a chi resta davanti.

| Fire | Pietra | Holy |
|---|---|---|
| 110 danni e Bruciatura | 60 danni e Radici per 1,2 secondi | Cura gli alleati di 70 e chi lancia di 40 |

### W · Ventaglio [freccia]

Cinque frecce in un cono lungo 6, di 60°. Ogni persona ne prende una sola. Max 5. Camminando.
25 mana, ogni 12 secondi.

**Perché:** è l'unica W ad area che si lancia senza fermarsi. Tiene indietro la prima fila di
chi insegue.

| Fire | Pietra | Holy |
|---|---|---|
| 120 danni | 70 danni e spinge via di 1,5 | Cura gli alleati di 60, ferisce i nemici di 50 |

### W · Frecce esplosive

Per 6 secondi ogni freccia di chi lancia scoppia sulla persona colpita, e prende anche chi le sta
entro 2. Vale per attacco automatico, Q, Ventaglio ed E. Parte subito, senza fermarsi. 25 mana,
ogni 20 secondi.

Ogni persona prende **al massimo uno scoppio per tiro**. Senza questo limite, una freccia che
attraversa 15 persone vicine farebbe 15 scoppi su ognuna.

**Perché:** premia chi la accende prima della E, quando i nemici sono già ammassati.

| Fire | Pietra | Holy |
|---|---|---|
| Le frecce fanno +20% di danni. Lo scoppio fa metà del danno della freccia | Lo scoppio fa 15 danni e rallenta per 1 secondo | Lo scoppio cura di 15 gli alleati vicini |

### W · Trappola

Cerchio di raggio 1,5, fino a 5. Resta nascosta a terra per 10 secondi e scatta quando ci passa la
prima persona adatta: un nemico, oppure un alleato con Holy. Max 3. Camminando. 20 mana, ogni 14
secondi.

**Perché:** copre una ritirata o un passaggio. I nemici la vedono solo entro 3 caselle.

| Fire | Pietra | Holy |
|---|---|---|
| 80 danni e **Torcia** per 4 secondi: chi la porta e i suoi compagni entro 2 prendono 20 danni al secondo | 60 danni e Radici per 1,5 secondi | Cura gli alleati di 80 |

### E · Freccia del drago (Arco ricurvo) [freccia]

Una freccia enorme: proiettile largo 2,5, fino a 9. Attraversa tutti. Max 15. Fermo per mezzo
secondo. 45 mana, ogni 30 secondi.

**Prende forza attraversando.** Il primo colpito prende il 100%, il secondo il 110%, il terzo il
120%, il quarto il 130%. Tutti gli altri di nuovo il 100%. Vale per danni e cure.

**Perché:** è un colpo solo, da mirare bene lungo la fila nemica, e punisce chi si nasconde dietro.
Con Pietra è la spell migliore per staccarsi da chi insegue.

| Fire | Pietra | Holy |
|---|---|---|
| 320 danni e Bruciatura | 130 danni e trascina i nemici di 3 in avanti | Cura gli alleati di 170, ferisce i nemici di 80 |

### E · Frecce dal cielo (Arco lungo) [freccia]

Cerchio a terra di raggio 3, fino a 8. Piovono frecce per 4 secondi, una volta ogni mezzo secondo.
Max 15. Fermo. 45 mana, ogni 35 secondi.

**Perché:** rende al massimo su chi non può uscire, quindi va lanciata dopo un Clap o una Morsa.

| Fire | Pietra | Holy |
|---|---|---|
| 60 danni ogni volta, in tutto 480 | 20 danni ogni volta, in tutto 160. Rallentati finché restano dentro | Cura 30 ogni volta, in tutto 240 |

## Staffe da mago

Controllano il terreno da lontano, ma spesso da ferme. Attacco automatico a 7 caselle, ogni
1,1 secondi.

### Q · Sfera

Proiettile fino a 8, scoppia in un cerchio di raggio 1. Max 3. Fermo.

**Perché:** colpisce anche chi sta accanto al bersaglio. Bisogna fermarsi, ed è il prezzo
rispetto alla Freccia.

| Fire | Pietra | Holy |
|---|---|---|
| 60 danni e Bruciatura | 55 danni. Chi è colpito tre volte in 5 secondi resta con le Radici per 1 secondo | Cura gli alleati di 16, ferisce i nemici di 50 |

### Q · Scintilla

Una persona entro 6. Max 1. Camminando.

**Perché:** non si può sbagliare e si lancia muovendosi. È la Q sicura, e arriva meno lontano.
Le Staffe non hanno una Q di movimento.

| Fire | Pietra | Holy |
|---|---|---|
| 52 danni, 30 in più se sta già bruciando | 50 danni. Scudo di 18 a chi lancia, per 2 secondi | Cura un alleato di 24, oppure fa 60 danni a un nemico |

### W · Balzo (movimento)

Teletrasporto di 5. Colpisce un cerchio di raggio 2 dove arriva. Max 5. 25 mana, ogni 16
secondi.

**Perché:** passa oltre persone e muri di spell. È la fuga migliore, su un'arma che per il
resto sta ferma.

| Fire | Pietra | Holy |
|---|---|---|
| 95 danni e Bruciatura | 60 danni e spinge via di 2 | Cura di 65 gli alleati, compreso chi lancia |

### W · Cerchio

Cerchio a terra di raggio 2,5, fino a 7, per 5 secondi. Max 10. Fermo. 30 mana, ogni 16
secondi.

**Perché:** è la zona di tutti i giorni. Con Pietra è il Clap piccolo, lanciato da lontano.

| Fire | Pietra | Holy |
|---|---|---|
| 42 danni al secondo, in tutto 210 | **Raduna:** tira i nemici di 2 verso il centro, una volta. Poi li rallenta per 2 secondi | Cura 28 al secondo, in tutto 140 |

### W · Barriera

Muro largo 6 che nasce **a una casella da chi lancia**, dalla parte in cui mira. La distanza non
si sceglie, la direzione sì. Resta 4 secondi. Max 10. Fermo. 35 mana, ogni 18 secondi.

Con i comandi «Al rilascio» e «Con conferma» il muro si vede prima di lanciare, e gira tutto
attorno a chi lancia seguendo il mouse. Con «Al clic» nasce subito verso il mouse.

**Perché:** copre una ritirata o protegge i compagni che stanno dietro. Per tagliare in due un
gruppo bisogna entrarci. Agisce una volta sola su ogni persona, tranne con Pietra.

| Fire | Pietra | Holy |
|---|---|---|
| Chi passa prende 90 danni e Bruciatura | I nemici non passano | Gli alleati che passano recuperano 70 e vanno In scia per 2 secondi |

### W · Alone

Cerchio di raggio 3 che segue chi lancia. **[Resta acceso](#spell-che-restano-accese-toggle)** finché
non lo si spegne o finisce il mana: ne consuma 8 al secondo. Max 8. Non rallenta chi lo porta, che
intanto usa le altre spell. L'attesa è di 10 secondi e parte quando si spegne.

**Perché:** permette a una Staffa di essere utile mentre il gruppo si sposta. Seguiva già chi lancia,
quindi è la spell che cambia meno diventando un interruttore.

| Fire | Pietra | Holy |
|---|---|---|
| 10 danni al secondo | Gli alleati vicini subiscono −8% di danni | Cura 6 al secondo |

Quanto dura, senza lanciare altro:

| | Mana | Ne recupera | Resta acceso |
|---|---|---|---|
| Senza stoffa | 200 | 3,5 al secondo | 44 secondi |
| Tutta la stoffa di tier 3 | 520 | 6,1 al secondo | Circa 4 minuti e mezzo |

Il consumo è sempre più alto di quanto si recupera, quindi nessuno può tenerlo acceso per sempre. I
valori sono bassi per lo stesso motivo: prima agiva 5 secondi su 18. Fire non dà più Bruciatura,
perché un cerchio sempre acceso la terrebbe al massimo su tutti. Due Aloni con la stessa runa non si
sommano sulla stessa persona.

### E · Morsa (Pastorale)

Cerchio a terra di raggio 3, come Alone, fino a 7. Max 10. Fermo per 0,8 secondi, con il segno a
terra visibile. 55 mana, ogni 40 secondi. Colpisce in due tempi:

1.  **Arriva, parte fissa con ogni runa:** stordisce per 0,8 secondi tutti i nemici nel cerchio.
2.  **Esplode dopo 0,3 secondi:** scatta l'effetto della runa.

**Perché:** ferma i nemici nel momento scelto dal gruppo. Il cerchio è piccolo e il lancio si
vede: da sola prende poche persone, dopo un Clap le prende quasi tutte.

| Fire | Pietra | Holy |
|---|---|---|
| L'esplosione fa 330 danni | L'esplosione fa 140 danni e lo stordimento dura 1,5 secondi in tutto | L'esplosione cura di 190 gli alleati nel cerchio, ferisce i nemici di 80 |

### E · Cataclisma (Verga)

**Si mira con due punti.** Il primo dice dove comincia, fino a 5 caselle. Il secondo dice verso
dove va. Da lì parte una striscia lunga 7 e larga 3. Si riempie in 0,4 secondi, poi colpisce
insieme tutti quelli che ci sono dentro, e lascia una **scia** per 3 secondi. Max 15. Fermo per
0,7 secondi, contro il secondo intero della Valanga di oggi. 50 mana, ogni 35 secondi.

| Comando | Primo punto | Secondo punto |
|---|---|---|
| Al rilascio | Si preme E | Si trascina il mouse e si lascia E |
| Al clic | Si preme E | Si preme E di nuovo |
| Con conferma | Clic sinistro | Clic sinistro di nuovo |

**Perché:** la striscia può andare anche di lato o verso chi lancia. Si può quindi prendere una
fila nemica per il lungo, o chiudere un'uscita, senza spostarsi.

| Fire | Pietra | Holy |
|---|---|---|
| 320 danni. La scia brucia: 30 al secondo | 140 danni e Difesa spezzata per 4 secondi. La scia rallenta | Cura gli alleati di 150, ferisce i nemici di 60. La scia cura 25 al secondo |

## Come lavorano insieme

**Un Clap di gruppo.** La Flamberga entra con Fianco e chiama il via. I secondi partono da lì:

| Secondo | Che cosa succede |
|---|---|
| 0 | La Flamberga lancia Mareggiata. Il Pastorale mira Morsa nel punto dove finiranno i nemici |
| 0,4 | Le Verghe lanciano Cataclisma. Gli archi hanno già acceso Frecce esplosive |
| 0,5–0,8 | Mareggiata risucchia i nemici in un mucchio |
| 0,8 | Morsa arriva e li stordisce fino a 1,6 |
| 1,1–1,5 | Morsa esplode, i Cataclismi attraversano il mucchio, arrivano le Frecce del drago |
| 1,6 in poi | Chi è vivo può muoversi, ma è dentro le Frecce dal cielo e le scie |

Il margine è di pochi decimi, quindi serve qualcuno che chiami il via. Chi si difende ha circa un
secondo: può uscire dal cono prima che parta, saltare via con Fianco o Balzo, o farsi curare con
Holy.

**Una ritirata di gruppo.** Tutti camminano a 4 caselle al secondo. La distanza cambia così:

*   Una spell normale da fermo dura 0,35 secondi e fa perdere 1,4 caselle. Camminando ne fa
    perdere circa 0,4.
*   Un −30% per 2 secondi su chi insegue vale 2,4 caselle.
*   Una spell di movimento vale da 2 a 5 caselle, poi bisogna aspettare.

Una persona sola usa il suo salto e poi viene raggiunta. In cinque ci si dà il cambio:
Barriera con Pietra alle spalle, Ventaglio e Freccia del drago con Pietra, una Trappola, poi
Barriera con Holy per far correre tutti. In 50 contro 50 non si ferma il gruppo nemico, lo si
**allunga**: i primi arrivano senza gli altri, e lì conviene girarsi.

Chi insegue ha le Spade: Fianco, Affondo e Danza coprono fino a 15 caselle in tutto.

## Difendersi: le spell delle armature

Le armature restano quelle di oggi: nove pezzi, tre per materiale. Cambiano le spell che
offrono, da cinque a **tre per pezzo**. Ogni pezzo risponde a una domanda:

| | Domanda |
|---|---|
| **Elmo** (R) | Come reagisco, quando mi bloccano o quando qualcuno sta per colpire? |
| **Armatura** (D) | Come sopravvivo al colpo? |
| **Scarpe** (F) | Come esco, o come resto dove sono? |

| | Per chi |
|---|---|
| **Stoffa** | Difende il gruppo, ma chi la porta è fragile |
| **Cuoio** | Difende solo chi la porta, e premia il momento giusto |
| **Piastre** | Tiene la prima fila |

«Oggi» vuol dire che la spell resta com'è.

### Elmi

| Pezzo | Spell | Che cosa fa | Serve contro | Stato |
|---|---|---|---|---|
| Stoffa | **Purezza** | Toglie gli effetti negativi agli alleati entro 6. Max 10 | Radici, Difesa spezzata, Bruciatura | Si aggiunge il massimo |
| Stoffa | **Filo di vita** | Cura molto l'alleato più ferito entro 8, senza mirare | Un compagno preso da un Clap | Oggi |
| Stoffa | **Ispirazione** | Dà 50 mana agli alleati entro 6. Max 10 | Gli scontri lunghi | Si aggiunge il massimo |
| Cuoio | **Purificazione** | Toglie gli effetti negativi a sé, e per 1,5 secondi nessuno lo blocca o lo sposta. **Funziona anche da storditi** | Morsa | Cambia. Attesa da 20 a 35 secondi |
| Cuoio | **Fischio** | Un alleato entro 10 corre per 3 secondi, e niente lo rallenta | Scie e zone | Oggi |
| Cuoio | **Preda** | Un nemico entro 10 subisce +20% di danni per 6 secondi | Chi cura: dice a tutti chi colpire | Oggi |
| Piastre | **Visiera calata** | Per 3 secondi niente lo stordisce o lo zittisce, ma cammina più piano | Morsa, se la si vede arrivare | Attesa da 24 a 30 secondi |
| Piastre | **Ruggito** | Silenzio e niente buff ai nemici entro 4. Max 10 | **Interrompe** Mareggiata, Morsa e Cataclisma durante il lancio | Si aggiunge il massimo |
| Piastre | **Provocazione** | I mostri entro 6 attaccano lui | Drago e dungeon. Contro i giocatori non fa niente | Oggi |

### Armature

| Pezzo | Spell | Che cosa fa | Serve contro | Stato |
|---|---|---|---|---|
| Stoffa | **Velo** | Scudo di 80 agli alleati entro 5, per 5 secondi. Max 10 | Il colpo dopo un Clap | È la Barriera di oggi. Cambia nome perché ora Barriera è la W delle Staffe |
| Stoffa | **Cerchio di protezione** | Si piazza a terra entro 5, raggio 3, per 5 secondi. Gli alleati dentro hanno +40% alle difese e sono **immuni a tutti e cinque i controlli**. Max 10 | Mareggiata, Morsa | Cambia: oggi rende immuni solo agli spostamenti. Attesa da 28 a 35 secondi |
| Stoffa | **Muro di vento** | Un muro largo 5, a 1,5 caselle da chi lancia. I nemici che lo toccano vengono **respinti di 2**. Dura **finché si tiene premuto**, al massimo 4 secondi, stando fermi | Spade che inseguono, chi vuole entrare per un Clap | **Nuova**, 35 mana, ogni 30 secondi. Prende il posto di Crisalide |
| Cuoio | **Controtempo** | Per 1 secondo aspetta il colpo. La prima spell nemica che lo tocca da quel momento gli fa −60% di danni, in tutte le sue parti, e lui va In scia per 2 secondi. **Si può premere anche mentre lo spostano.** Se non arriva niente è sprecata | Morsa, Freccia del drago, Cataclisma | **Nuova**, ogni 24 secondi |
| Cuoio | **Toppa** | Si cura da 45 a 165, quanto più è ferito | Chi è sopravvissuto al Clap | Oggi |
| Cuoio | **Fumogeno** | Per 4 secondi i nemici entro 3 fanno −40% di danni | Spade addosso | Oggi |
| Piastre | **Muraglia** | Per 3 secondi cammina con lo scudo alzato: le frecce e i proiettili che lo toccano **si fermano** | Freccia, Freccia del drago. Salva chi sta dietro | **Nuova**, ogni 30 secondi |
| Piastre | **Pelle di pietra** | Per 4 secondi subisce −40% di danni | Qualsiasi colpo previsto | Oggi |
| Piastre | **Scudo umano** | Un alleato entro 7 subisce −40% di danni per 4 secondi | Un compagno preso di mira | Oggi |

**Cerchio di protezione, i limiti.** Non libera chi è già bloccato: bisogna essere dentro prima.
L'immunità dura al massimo 5 secondi di fila, poi per 15 secondi nessun altro Cerchio la ridà:
restano solo le difese. Così un gruppo non può passare da un Cerchio all'altro ed essere sempre
immune. Chi attacca può anche approfittarne: il gruppo sta fermo e vicino, che è ciò che serve a
Cataclisma e a Frecce dal cielo.

**Muro di vento, come si usa.** Si preme D guardando dove lo si vuole. Il muro nasce subito, resta
in quel punto, e sparisce appena si lascia il tasto. Funziona così con tutti e tre i modi di
lanciare. Gli alleati lo attraversano. Lo fanno sparire uno stordimento, un silenzio o uno
spostamento su chi lo tiene. Lo superano:

*   chi scatta o si teletrasporta, come con il Muro di fuoco di oggi;
*   chi è immune agli spostamenti;
*   le frecce e le sfere. Per fermare quelle c'è Muraglia: il vento ferma le persone, le piastre
    fermano i proiettili.

### Scarpe

| Pezzo | Spell | Che cosa fa | Serve contro | Stato |
|---|---|---|---|---|
| Stoffa | **Passo di luce** | Teletrasporto di 4 | Uscire da un cono o da una striscia | Oggi |
| Stoffa | **Scia** | Gli alleati entro 6 vanno a +40% per 3 secondi. Max 10 | Far uscire tutti da una zona, o ritirarsi | Si aggiunge il massimo |
| Stoffa | **Folata** | Spinge via di 3 i nemici entro 3 | Spade addosso | Oggi |
| Cuoio | **Capriola** | Scatto di 3,5, ogni 10 secondi | Un colpo che si vede arrivare | Oggi |
| Cuoio | **Scatto** | +60% di velocità per 3 secondi | Inseguire o scappare | Oggi |
| Cuoio | **Campo di gelo** | Rallenta i nemici entro 3 | Chi insegue | Oggi |
| Piastre | **Passo pesante** | Per 3 secondi niente lo sposta o lo rallenta | **Mareggiata:** resta in piedi mentre gli altri vengono risucchiati | Da 5 a 3 secondi, attesa da 20 a 30 |
| Piastre | **Carica** | Scatto di 5 sul primo nemico, lo blocca e si protegge | Chi lancia da lontano | Oggi |
| Piastre | **Solco** | Linea lunga 6 che rallenta per 3 secondi chi la calpesta | Chi insegue | Oggi |

### Come ci si difende da un Clap

I secondi sono quelli dell'attacco descritto in [Come lavorano insieme](#come-lavorano-insieme):

| Secondo | Che cosa arriva | Chi si salva |
|---|---|---|
| 0–0,5 | Il cono di Mareggiata è a terra | Chi esce con Capriola o Passo di luce. Tutti, se qualcuno usa Ruggito su chi lancia |
| 0,5–0,8 | Il risucchio | Chi ha già acceso Passo pesante o sta in un Cerchio di protezione |
| 0,8 | Morsa stordisce | Chi ha già Visiera calata o sta in un Cerchio di protezione. Chi usa subito Purificazione |
| 1,1–1,5 | Le esplosioni | Chi ha acceso Pelle di pietra prima del risucchio. Chi ha premuto Controtempo durante il risucchio, ma solo contro Morsa. Chi riceve Velo o Scudo umano da un compagno rimasto fuori |
| Dopo | Scie e Frecce dal cielo | Chi riceve Scia, Fischio, Purezza o Filo di vita |

Mentre si viene risucchiati non si può lanciare niente, come oggi quando qualcuno spinge o tira.
Fanno eccezione Controtempo e Purificazione. Tutto il resto va premuto prima, cioè nel mezzo
secondo in cui si vede il cono.

Muro di vento serve ancora prima: tiene lontana la Flamberga, che per lanciare deve arrivare a 5
caselle. Se però entra con Fianco, il muro non la ferma.

La difesa migliore resta non farsi trovare tutti vicini.

### Che cosa sparisce dai pezzi

Ventuno spell non sono più offerte: Scudo arcano, Mente accesa, Grido di guerra, Sangue freddo,
Testata, Adunata, Rigenerazione, Crisalide, Fodera di rune, Sete di sangue, Adrenalina, Chiodi
sparsi, Spine, Calamita, Scoppio di piastre, Rugiada, Scintille, Sgambetto, Sulle tracce, Salto
sismico, Piantato.

**Calamita** va tolta per forza: tira a sé i nemici entro 5 ogni 20 secondi, con qualunque arma.
Sarebbe una Mareggiata più comoda, e nessuno prenderebbe la Flamberga.

Durante la prova i loro file restano, quindi si può tornare indietro cambiando nove righe. Chi
aveva scelto una di queste spell trova la prima del pezzo.

## Technical Plan

Prima `#[spell]` e ciò che gli serve intorno, poi oggetti, NPC e la finestra per ispezionare.
Il piano di implementazione (con il percorso minimo giocabile per provare subito le armi e la lista per cancellare un tipo di arma senza perdita dati) è in [design_draft_implementazione.md](design_draft_implementazione.md); economia, Gold, rarità, durabilità e NPC sono approfonditi in [design_draft_economia_rune.md](design_draft_economia_rune.md). L'arena da 50 è esclusa da questa fase di lavoro.

### Come viaggia una spell

```mermaid
flowchart LR
    K["Tasto e mouse"] --> R["Richiesta: spell e mira"]
    R --> C{"Si può?"}
    C -- "no" --> N["Messaggio: non pronta, stordito, senza mana"]
    C -- "sì" --> L["Lancio: si legge la runa e si blocca la mira"]
    L --> P["Passi, uno dopo l'altro"]
    P --> A["Chi c'è nell'area, fino al massimo"]
    A --> F["Parte fissa"]
    F --> E["Parte della runa"]
```

La strada è quella di oggi: vale per giocatori, nemici e drago. Le novità sono la runa, il numero
massimo e la divisione fra parte fissa e parte della runa. Il server legge la runa dall'arma quando
la spell parte, e la spell se la porta dietro fino alla fine.

### Com'è una spell oggi

Una spell è una struct con dei campi. Questa è la Valanga del bastone di gelo:

```text
#[spell(
    key = "avalanche",            // nome nei salvataggi, non cambia mai
    name = "Valanga",
    cooldown = 32.0,
    cast_time = SLOW,             // 1 secondo
    mana = 50.0,
    school = Magic,               // contro quale difesa
    targeting = Direction,        // verso il mouse
    look = Frost,                 // solo l'aspetto
    steps = [hit(line(8.0, 4.0), &[damage(340.0), push(2.5), inflict(Chilled)])],
)]
pub struct Avalanche {}
```

La parte importante è `steps`: ogni passo dice **quando**, **dove** e **che cosa succede**. Per
esempio «subito, in una linea 8 × 4: 340 danni, spinge di 2,5, gela».

### Che cosa si aggiunge a `#[spell]`

Un campo che manca vale come oggi, quindi le 204 spell esistenti non si toccano.

| Campo nuovo | Che cosa dice | Chi lo usa |
|---|---|---|
| `most = 10` | Quante persone prende al massimo. Tra i nemici vince chi è più vicino al centro, tra gli alleati chi è più ferito. Un proiettile conta quelle che attraversa | Tutte le nuove |
| `rune(forma)` in `steps` | Un passo il cui effetto lo mette la runa. `hit(forma, effetti)` resta la parte fissa | Tutte le nuove |
| `recast = ...` | Quante volte, entro quanto tempo, e l'attesa per ogni numero di lanci | Danza |
| `tags = [Arrow]` | Che cos'è la spell: Freccia, Clap, Movimento, Zona, Muro. Prende il posto di `is_arrow` | Le frecce |
| `targeting = Path { .. }` | Mira con due punti: dove comincia e verso dove va | Cataclisma |
| `gather(avanti)` fra gli effetti | Tira verso un punto a tante caselle dall'inizio dell'area. Con zero, verso il centro | Mareggiata, Cerchio con Pietra |
| `.ahead(1.0)` su un passo | Sposta l'area in avanti, nella direzione in cui si mira | Barriera |
| `leap = Back` o `Walking` | Il salto va all'indietro, o dove si sta camminando, mentre si mira altrove | Salto indietro, Tiro in corsa |
| `waits = 10.0` | Resta a terra e scatta quando entra la prima persona adatta | Trappola |
| `even_while = [Stun, Shove]` | Si può lanciare anche da storditi, o mentre si viene spostati | Purificazione, Controtempo (solo `Shove`) |
| `held = true` | Dura finché si tiene premuto. `channel`, che c'è già, dice il tempo massimo | Muro di vento |
| `toggle = true` | [Resta accesa](#spell-che-restano-accese-toggle) finché non la si spegne | Alone |
| `drain = ...` | Quanto mana consuma ogni tot secondi, mentre [è canalizzata](#spell-canalizzate-channel) o accesa | Alone |
| `.at_end()` su un passo | Agisce alla fine della canalizzazione | Nessuna, per ora |
| `escalation = ...` | [Quanto danno a ognuno](#quanto-danno-a-ognuno-escalation), in base a chi viene colpito prima | Freccia del drago |

`#[item]` guadagna `penetration = 0.1`, una statistica come le altre: si vede nella scheda
dell'arma e nella finestra **i**. Il nome è diverso da `pierces`, che c'è già e vuol dire un'altra
cosa: la freccia che attraversa le persone.

`#[buff]` e `#[debuff]` guadagnano sei campi:

| Campo nuovo | Che cosa dice | Chi lo usa |
|---|---|---|
| `aura = ...` | [Un cerchio attorno a chi lo porta](#un-cerchio-attorno-a-una-persona-aura), che agisce su chi gli sta vicino | Torcia |
| `boosts = Arrow` | Potenzia solo le spell con quell'etichetta | Frecce esplosive |
| `at_full = Rooted` | Quando arriva al massimo delle volte, diventa un altro effetto | Sfera con Pietra |
| `stops_projectiles` | I proiettili nemici si fermano su chi ce l'ha | Muraglia |
| `parries = 0.6` | Riduce tutti i danni del primo lancio nemico che arriva, poi finisce. Un lancio che aveva già toccato la persona non conta | Controtempo |
| `rests = (5.0, 15.0)` | Dura al massimo 5 secondi di fila, poi non si può riavere per 15 | L'immunità di Cerchio di protezione |

### Sei spell nuove, scritte

Sono schemi. Le prime cinque mostrano solo la forma, uguale per tutte le rune: gli effetti stanno
nello stesso file e sono [qui sotto](#dove-stanno-gli-effetti-delle-rune). L'ultima è di
un'armatura, quindi non ha rune.

```text
// Taglio: un cono, e tutto il resto lo fa la runa.
#[spell(key = "slice", name = "Taglio", cooldown = RHYTHM, cast_time = QUICK, walk = Slowed(0.3),
        targeting = Direction, most = 5,
        steps = [rune(cone(3.0, 90.0))])]

// Danza: si rilancia fino a tre volte, e l'attesa cresce.
#[spell(key = "dance", name = "Danza", mana = 15.0, motion = dash(3.0, 0.15),
        targeting = Direction, most = 3, tags = [Movement],
        recast = Recast { within: 4.0, cooldowns: [14.0, 22.0, 30.0] },
        steps = [rune(line(3.0, 1.0))])]

// Mareggiata: prima la parte fissa raduna, poi arriva la runa.
#[spell(key = "tidal_pull", name = "Mareggiata", cooldown = 35.0, cast_time = 0.5, mana = 50.0,
        targeting = Direction, most = 20, tags = [Clap],
        steps = [hit(cone(5.0, 120.0), [gather(2.0)]),
                 rune(cone(5.0, 120.0)).after(0.3)])]

// Morsa: stordisce sempre, dopo 0,3 secondi esplode.
#[spell(key = "grip", name = "Morsa", cooldown = 40.0, cast_time = 0.8, mana = 55.0,
        targeting = Ground, range = 7.0, most = 10,
        steps = [hit(circle(3.0), [inflict(Stunned.lasting(0.8))]),
                 rune(circle(3.0)).after(0.3)])]

// Cataclisma: due punti, un colpo e sei battiti di scia.
#[spell(key = "cataclysm", name = "Cataclisma", cooldown = 35.0, cast_time = 0.7, mana = 50.0,
        targeting = Path { start: 5.0 }, most = 15, tags = [Zone],
        steps = [rune(line(7.0, 3.0)).after(0.4),
                 rune_trail(line(7.0, 3.0), every 0.5, for 3.0)])]

// Muro di vento: respinge ogni decimo di secondo, finché si tiene premuto.
#[spell(key = "wind_wall", name = "Muro di vento", cooldown = 30.0, cast_time = INSTANT,
        channel = 4.0, held = true, mana = 35.0, targeting = Direction, tags = [Wall],
        steps = repeat::<40>(0.1, wall(5.0, 0.6), [repel(2.0)]).ahead(1.5))]
```

### Come funzionano i casi difficili

*   **Rilanciare.** Al primo E il personaggio riceve uno stato «può rilanciare», con il tempo e i
    lanci rimasti. L'icona li mostra. L'attesa parte quando finisce uno dei due, e vale quella del
    numero di scatti usati. Finisce anche se si muore o si cambia arma.
*   **Due punti.** La richiesta porta un secondo punto. Il server riporta il primo entro 5 caselle.
    Dal secondo legge solo la direzione, quindi non c'è altro da controllare. Se i due punti
    coincidono, la striscia va da chi lancia verso il primo.
*   **Uno stordimento solo.** Morsa con Pietra stordisce due volte: con la parte fissa e con la
    runa. Oggi il secondo stordimento durerebbe la metà. Gli effetti dello stesso lancio devono
    contare una volta sola nella resistenza.
*   **Uno scoppio per tiro.** Oggi vale già per le frecce ad area. Una freccia che attraversa
    colpisce invece una persona alla volta, quindi il proiettile deve ricordare chi ha già preso uno
    scoppio.
*   **Trappola nascosta.** Il server la manda agli avversari solo quando sono entro 3 caselle. Se la
    nascondesse solo il disegno, un programma modificato la vedrebbe sempre.
*   **Rallentamenti.** Una regola nuova limita a 6 secondi su 10 quelli delle armi con la runa e delle
    armature. Quelli delle armi di oggi non cambiano.
*   **Tenere premuto.** Quando si lascia il tasto, il gioco lo dice al server, e il muro sparisce. Se
    il messaggio non arriva mai, per esempio perché la connessione è caduta, il server lo toglie
    comunque dopo 4 secondi. L'attesa parte quando si preme.

### Dove stanno gli effetti delle rune

**Deciso dall'autore: nel file della spell, e ci devono essere sempre tutti.** Aprendo il file si
vede l'intera spell. Questa è Morsa, completa:

```text
#[spell(
    key = "grip",
    name = "Morsa",
    cooldown = 40.0,
    cast_time = 0.8,
    mana = 55.0,
    targeting = Ground,
    range = 7.0,
    most = 10,
    steps = [hit(circle(3.0), [inflict(Stunned.lasting(0.8))]),
             rune(circle(3.0)).after(0.3)],
    fire  = [damage(330.0)],
    stone = [damage(140.0), inflict(Stunned.lasting(1.2))],   // 0,3 + 1,2 = 1,5 in tutto
    holy  = [heal(190.0), damage(80.0)],
    plain = [damage(130.0)],                                  // senza runa
)]
pub struct Grip {}
```

«Sempre tutto» è una regola controllata dalla compilazione, non una buona abitudine. Il gioco non
si compila se:

*   una spell con un passo `rune` non ha gli effetti di tutte le rune e quello senza runa, o ne ha uno
    vuoto;
*   una spell con una scia non ha anche `fire_trail`, `stone_trail`, `holy_trail` e `plain_trail`;
*   una spell ha gli effetti delle rune ma nessun passo che li usa.

Il messaggio dice quale spell e quale runa mancano. Aggiungendo Frost, la compilazione elenca le 24
spell da completare, quindi non se ne può dimenticare una.

### Tre modi di scrivere un effetto

Ciò che si usa spesso è un campo, ciò che è unico è codice. Prima si guarda se basta un campo:

| Che cosa si vuole | Dove si scrive |
|---|---|
| Esplode dopo un po' | `.after(0.3)` su un passo |
| Il secondo colpito prende più del primo, il terzo di più ancora | `escalation` nella spell |
| Un cerchio di danni attorno alla persona colpita, che la segue | `aura` in un `#[debuff]` |
| Un effetto diverso su persone, mostri e boss | `on_hit` in `impl Action` |
| Resta accesa finché non la si spegne, e nessuno può toglierla | `toggle` nella spell |
| Più si tiene premuto, più è forte | `on_end` in `impl Action` |
| Dopo 3 secondi, **solo se** la persona è ancora marchiata | `on_timer` in `impl Action` |

I campi hanno un vantaggio: il segno a terra e la scheda si creano da soli. Il codice può fare tutto,
ma va descritto a mano in `note`.

### Quanto danno a ognuno: `escalation`

Oggi c'è una regola sola per tutto il gioco: fra giocatori, +5% per ogni persona colpita dalla terza
in poi, fino a +25%, uguale per tutti i colpiti. Ora ogni spell sceglie la sua:

| Valore | Che cosa succede |
|---|---|
| `Crowd` | La regola di oggi. È il valore di chi non scrive niente |
| `Even` | Stesso danno a tutti, quanti che siano |
| `Order { each: [...], rest: ... }` | Un valore per il primo colpito, uno per il secondo, e così via. `rest` è per tutti gli altri |

```text
// Il primo prende il 100%, poi 120%, 150% e 200%. Dal quinto in poi nessun danno.
escalation = Order { each: [1.0, 1.2, 1.5, 2.0], rest: 0.0 }

// Il contrario: perde forza a ogni persona, ma non scende sotto il 40%.
escalation = Order { each: [1.0, 0.8, 0.6], rest: 0.4 }
```

*   **Chi è il primo.** Per una freccia che attraversa, il primo che incontra. Per un'area, il più
    vicino al suo centro, o a chi lancia se è un cono o una linea.
*   **Che cosa cambia.** Danni e cure. Stordimenti, spinte e altri effetti restano uguali per tutti,
    anche con `rest: 0.0`. Per non toccare affatto gli altri c'è già `most`.
*   **Quando ricomincia.** A ogni passo e per ogni proiettile. Una zona che colpisce otto volte conta
    otto volte da capo.
*   `Order` vale anche contro i mostri. Le due regole non si sommano mai.

La usa **Freccia del drago**, con `Order { each: [1.0, 1.1, 1.2, 1.3], rest: 1.0 }`: chi sta dietro
alla prima fila prende un po' di più, quindi le piastre davanti non bastano a riparare.

### Un cerchio attorno a una persona: `aura`

È un effetto che si dà a una persona e che agisce su chi le sta vicino. La segue finché dura.

```text
#[debuff(
    key = "torch",
    name = "Torcia",
    duration = 4.0,
    school = Magic,
    aura = Aura {
        radius: 2.0,
        every: 0.5,
        side: Hostile,          // i nemici di chi l'ha lanciata
        bearer: true,           // colpisce anche chi la porta
        most: 5,
        effects: [damage(10.0)],
    },
)]
pub struct Torch {}
```

Con `#[buff]` e `side: Allied` diventa il contrario: un alleato che cura chi gli sta attorno.

*   Il cerchio si vede a terra, con il colore della runa.
*   Due Torce vicine non si sommano: ogni persona prende i danni di una sola.
*   Purezza e Purificazione la tolgono. Altrimenti ci si allontana dai compagni.
*   Un'aura non può dare un'altra aura: non si compila. Se potesse, si propagherebbe senza fine.

La usa **Trappola con Fire**: chi la calpesta prende fuoco e deve scegliere se restare con i
compagni.

### Spell canalizzate: `channel`

Una spell canalizzata continua per un tempo massimo, mentre chi la lancia non può usare quasi
nient'altro. Ognuna risponde a quattro domande. Le risposte si combinano come si vuole:

| Domanda | Risposte | Come si scrive | Oggi |
|---|---|---|---|
| **Quando costa?** | Solo all'inizio | `mana = 35.0` | C'è già |
| | Ogni tot secondi | `drain = Drain { mana: 5.0, every: 0.5 }` | **Nuovo** |
| | Tutti e due | Si scrivono entrambi | **Nuovo** |
| **Ci si muove?** | No | `walk = Still` | C'è già |
| | Sì, più piano | `walk = Slowed(0.4)` | C'è già |
| | Sì, normalmente | `walk = Free` | C'è già |
| **Quando agisce?** | Subito, e poi a ogni battito | I passi di sempre, con `.after(...)` | C'è già |
| | Alla fine | `.at_end()` su un passo | **Nuovo** |
| **Che cosa la interrompe?** | Stordimento, silenzio, spostamento | Non si scrive niente | C'è già |
| | Nessun controllo | `interruptible = false` | C'è già |

```text
// Un esempio, non una delle 24 spell: si carica camminando piano, consuma mana
// ogni mezzo secondo ed esplode alla fine.
#[spell(key = "charge_up", name = "Esempio", cooldown = 20.0, cast_time = INSTANT,
        channel = 3.0, held = true, walk = Slowed(0.4),
        drain = Drain { mana: 5.0, every: 0.5 },
        targeting = Ground, range = 6.0,
        steps = [hit(circle(2.5), [damage(300.0)]).at_end()])]
```

*   **`.at_end()` scatta** quando finisce il tempo, e anche quando si lascia il tasto prima, se c'è
    `held`. **Non scatta** se la spell viene interrotta: fermarla in tempo deve servire. Il segno a
    terra si vede per tutta la canalizzazione.
*   **Se finisce il mana**, vale come lasciare il tasto. Il consumo si paga all'inizio di ogni
    battito, quindi una spell non parte se non si può pagare almeno il primo.
*   **Non interrompibile non vuol dire invulnerabile.** Con `interruptible = false` chi viene stordito
    resta stordito e non può camminare, ma la spell continua. I danni li prende tutti. Oggi sono così
    Turbine e Crisalide.
*   La scheda lo dice già: «Canalizzata per 1,5 s, non si può interrompere». Si aggiungono il consumo
    e «agisce alla fine». Chi guarda deve capirlo prima di sprecare uno stordimento: la barra di
    lancio di una spell non interrompibile ha un bordo diverso.
*   **Mareggiata, Morsa e Cataclisma restano interrompibili.** Altrimenti Ruggito non servirebbe.

Muro di vento costa 35 mana all'inizio, si tiene da fermi, agisce subito e si può interrompere.

### L'attesa è del tasto

**Oggi è sbagliato.** Ogni spell ha la sua attesa. Fuori dal combattimento si può usare una Q,
scegliere l'altra Q e averla subito pronta. Lo stesso succede cambiando arma.

**Dopo:** l'attesa appartiene al tasto. Chi mette una spell nuova su quel tasto aspetta i secondi che
mancavano alla vecchia, poi la nuova è pronta.

| Che cosa si fa | Che cosa succede |
|---|---|
| Onda (12 secondi), poi dopo 2 secondi si sceglie Fianco | Fianco è pronto dopo 10 secondi |
| Si torna a Onda | Onda aspetta gli stessi secondi, non riparte da capo |
| Mareggiata (35 secondi), poi si prende un'altra arma | La sua E aspetta ciò che resta dei 35 secondi |
| Si toglie l'arma e la si rimette | L'attesa intanto continua a scendere |

*   Vale per tutti i tasti e per le armi di oggi, perché è un errore del gioco e non una scelta di
    questo sistema.
*   Nemici e boss non hanno tasti: per loro ogni spell tiene la sua attesa.
*   Entrare in arena azzera tutto, come oggi.
*   La barra sull'icona deve ricordare da quanti secondi si era partiti: oggi legge l'attesa della
    spell che c'è adesso, che può essere un'altra.

### Spell che restano accese: `toggle`

Si preme il tasto e la spell resta accesa **senza scadenza**. Si preme di nuovo e si spegne. Intanto si
lanciano le altre spell come sempre. La usa **Alone**:

```text
#[spell(key = "halo", name = "Alone", cooldown = 10.0, cast_time = INSTANT, mana = 0.0,
        targeting = Caster, most = 8, tags = [Zone],
        toggle = true,
        drain = Drain { mana: 8.0, every: 1.0 },   // finché è acceso
        steps = [rune(circle(3.0))],               // a ogni secondo, attorno a chi lancia
        fire  = [damage(10.0)],
        stone = [inflict(Sheltered.lasting(1.5))], // −8% ai danni subiti
        holy  = [heal(6.0)],
        plain = [damage(4.0)])]
```

**Nessuno può toglierla.** Ruggito e ogni altra spell che dice «rimuovi tutti i buff» la saltano. Il
gioco ha già i buff che non si possono togliere (`cleansable = false`) e li indica nella scheda: ciò
che un interruttore dà a chi lo tiene acceso diventa così da solo, qualunque buff sia.

| Che cosa succede | Resta accesa? |
|---|---|
| Ruggito, o un'altra spell che toglie i buff | Sì |
| Stordimento, silenzio, radici, spinta | Sì |
| Chi la usa la spegne | No, e l'attesa parte da qui |
| Finisce il mana | No, e l'attesa parte da qui |
| Cambia l'arma, il pezzo che la dà o la spell su quel tasto | No, e l'attesa parte da qui, sul tasto |
| Chi la usa muore, finisce [a terra](design_draft_ko.md), esce dal gioco, entra o esce da un'arena | No |

*   **Deve avere un prezzo.** Senza, nessuno la spegnerebbe mai: sarebbe un bonus fisso e un tasto
    sprecato. Il prezzo è mana al secondo, oppure un lato negativo dentro il buff, per esempio più
    danni subiti. Se mancano tutti e due, il gioco non si compila. Non si compila nemmeno se rende
    immuni a un controllo.
*   **Il mana.** Se ne recuperano 3,5 al secondo, 6,1 con tutta la stoffa di tier 3.
    Un consumo più alto la spegne dopo un po', uno più basso la lascia accesa per sempre, ma toglie
    mana alle altre spell.
*   **Vale solo per chi la tiene accesa.** Se dà un buff anche ai compagni vicini, a loro si può
    togliere. Lo riprendono al battito successivo, se sono ancora nel cerchio.
*   **Due uguali non si sommano** sulla stessa persona, come per le aure.
*   **Si deve vedere.** L'icona resta illuminata, senza conto alla rovescia. Gli altri vedono l'effetto
    addosso o a terra, con il colore della runa.
*   **In `Action`** non servono momenti nuovi. `on_channel` scatta ogni 0,25 secondi anche mentre è
    accesa, `cast.held()` dice da quanto, e `on_end` arriva quando si spegne e dice perché.

### Il codice: `impl Action`

`Action` c'è già, e 21 spell di oggi lo usano. Conosce solo due momenti: quando la spell parte e
quando colpisce qualcuno. Diventano otto. Si scrive solo quello che serve, gli altri non fanno
niente, quindi le 21 spell di oggi restano come sono.

| Momento | Quando succede | Esempio |
|---|---|---|
| `on_cast` | Si comincia a lanciare | Protegge chi lancia mentre è fermo |
| `on_release` (c'è già) | La spell parte | Cura subito il più ferito |
| `on_channel` | Ogni 0,25 secondi, finché si tiene premuto o la spell è accesa | Ogni battito è più forte del precedente |
| `on_step` | Un passo agisce, anche se non prende nessuno | Se ha preso almeno 5 persone, ridà mana |
| `on_hit` (c'è già) | Per ogni persona, mostro o boss colpito | Danni in più ai mostri |
| `on_timer` | È passato il tempo chiesto con `cast.wake(secondi, numero)` | Esplode solo se il bersaglio è ancora marchiato |
| `on_kill` | Un colpo della spell abbatte qualcuno | Fa tornare pronta la E |
| `on_end` | La spell finisce: completata, lasciata prima, interrotta o spenta | Più a lungo si è tenuta, più grande è lo scoppio |

In ogni momento il codice può **chiedere**:

| Domanda | Risposta |
|---|---|
| `cast.rune()` | Quale runa, o nessuna |
| `cast.step()`, `cast.turn()` | A quale passo siamo, a quale rilancio |
| `cast.held()` | Da quanti secondi si tiene premuto |
| `cast.hit().order` | Se è il primo, il secondo o il terzo colpito |
| `cast.hit().kind` | Se è una persona, un mostro o un boss |
| Quelle di oggi | Amico o nemico, posizione, vita rimasta, effetti addosso, chi c'è intorno |

E può **fare**:

| Comando | Che cosa fa |
|---|---|
| `cast.damage`, `heal`, `inflict` e gli altri di oggi | Agisce su una persona |
| `cast.area(forma, dove, effetti)` | Colpisce subito tutta un'area |
| `cast.later(secondi, forma, dove, effetti)` | Mette il segno a terra e colpisce dopo. «Dove» può essere una persona, e allora il segno la segue |
| `cast.wake(secondi, numero)` | Chiede di essere richiamato più tardi, in `on_timer` |

Le Torce e gli altri effetti hanno i loro momenti, con le stesse domande e gli stessi comandi:
`on_apply` quando arriva, `on_tick` a ogni battito, `on_struck` quando chi lo porta viene colpito,
`on_leave` quando finisce, viene tolto o chi lo porta muore.

**Danza**, dove con Pietra solo il terzo scatto stordisce:

```text
impl Action for Dance {
    fn on_hit(&self, cast, target) {
        if cast.rune() == Stone && cast.turn() == 3 && è un nemico {
            cast.inflict(target, Stunned.lasting(1.0));
        }
    }
}
```

**Un esempio che usa più momenti insieme.** Non è una delle 24 spell:

```text
impl Action for Example {
    // Il primo colpito viene marchiato. I mostri prendono 80 danni in più.
    fn on_hit(&self, cast, target) {
        if cast.hit().order == 1 {
            cast.inflict(target, Marked.lasting(3.0));
            cast.wake(2.0, 1);
        }
        if cast.hit().kind == Mob {
            cast.damage(target, 80.0);
        }
    }

    // Due secondi dopo: se il marchio c'è ancora, attorno a lui compare un cerchio
    // che lo segue ed esplode dopo mezzo secondo.
    fn on_timer(&self, cast, _number) {
        if let Some(target) = chi ha ancora Marked {
            cast.later(0.5, circle(2.0), target, [damage(150.0)]);
        }
    }

    // Più si è tenuta la spell, più è grande lo scoppio finale.
    fn on_end(&self, cast, how) {
        if how != Interrupted {
            cast.area(circle(1.0 + cast.held()), cast.caster(), [damage(60.0)]);
        }
    }
}
```

**I limiti**, perché una spell non possa bloccare il server:

*   I danni fatti dal codice, da un'aura o da un timer **non** richiamano `on_hit`. Così è già oggi:
    altrimenti un colpo ne causerebbe un altro, senza fine. `on_kill` arriva una volta per persona.
*   Ogni lancio può avere al massimo 8 richiami e 8 colpi ritardati, entro 10 secondi.
*   Anche `cast.area` e `cast.later` rispettano `most`, e i loro danni passano da scudo e difese.
*   Una spell con `impl Action` ma senza `note` non si compila, come oggi. Chi gioca legge sempre anche
    l'effetto speciale.

### Senza runa

**Deciso dall'autore:** un'arma senza runa ha le stesse spell, con un effetto debole. Ogni file ha
quindi una quarta riga, `plain = [...]`, obbligatoria come le altre. Gli effetti sono 96: 24 spell per
tre rune, più l'arma senza runa.

La regola è una sola: **ferisce i nemici con circa il 40% dei danni di Fire, e nient'altro**. Niente
cure, scudi, Bruciatura o controlli. La parte fissa di Mareggiata e di Morsa resta. L'arma e i segni a
terra sono grigi, senza simbolo.

| Spade | Senza runa | Archi | Senza runa | Staffe | Senza runa |
|---|---|---|---|---|---|
| Taglio | 30 | Freccia | 22 | Sfera | 25 |
| Affondo | 50 | Tiro in corsa | 45 | Scintilla | 22 |
| Fianco | 45 | Salto indietro | 45 | Balzo | 40 |
| Furore | +10% ai danni | Ventaglio | 48 | Cerchio | 17 al secondo |
| Onda | 70 | Frecce esplosive | Scoppio al 20% della freccia | Barriera | 36 a chi passa |
| Fendente dall'alto | 90 | Trappola | 55 | Alone | 4 al secondo |
| Danza | 50 per scatto | Freccia del drago | 125 | Morsa | 130 |
| Mareggiata | 90 | Frecce dal cielo | 18 ogni volta | Cataclisma | 125, scia 12 al secondo |

### Come si scrivono

Oggi ogni arma ripete l'elenco delle sue Q e W. Con `#[category]` l'elenco sta una volta sola
nel ramo, e l'arma dice solo il ramo e la sua E:

```text
#[category(key = "swords", name = "Spade", q = [Taglio, Affondo],
           w = [Fianco, Furore, Onda, FendenteDallAlto])]
struct Swords

#[item(key = "sabre", name = "Sciabola", category = Swords, e = Danza, ...)]
struct Sabre

#[rune(key = "fire", name = "Fire", color = ..., symbol = ...)]
struct Fire
```

Se un ramo ha più di due Q o di quattro W, o se a una spell manca l'effetto di una runa, il
gioco non si compila e dice che cosa manca.

### Che cosa si salva su un oggetto

Un oggetto oggi ricorda quale oggetto è, quanti sono, chi l'ha creato, le spell scelte e il numero di
serie. Si aggiungono quattro dati:

| Dato | Valori | Un oggetto già salvato |
|---|---|---|
| **Runa** | Il nome della runa, o nessuna. Solo le armi nuove | Nessuna |
| **Runa distrutta** | Sì o no | No |
| **Rarità** | Una delle cinque | Normal |
| **Durabilità** | Da 1% a 100%, in centesimi di punto | 100% |

*   Sono scritti **sull'oggetto**, non sul personaggio. Quindi passano da soli attraverso borsa,
    deposito, mercato, sacchette a terra e riavvii.
*   La runa si salva con il nome, come le spell. Se una runa viene cancellata dal gioco, l'arma torna
    senza runa e il personaggio entra lo stesso.
*   Materiali e cavalcature non hanno questi dati, quindi continuano a stare in pila.

### La rarità

Si estrae quando l'oggetto viene creato, e poi non cambia più.

![Il bordo delle cinque rarità](design_draft_immagini/rarity.png)

| Rarità | Bordo | Quanta strada fa verso il tier dopo | Probabilità |
|---|---|---|---|
| **Normal** | Grigio | 0% | 60% |
| **Good** | Verde | 20% | 25% |
| **Outstanding** | Blu | 45% | 10% |
| **Excellent** | Viola | 70% | 4% |
| **Masterpiece** | Oro doppio, con quattro borchie agli angoli | 95% | 1% |

La regola prende la differenza fra il tier dell'oggetto e quello dopo, e ne aggiunge una parte:

| | Normal | Good | Outstanding | Excellent | Masterpiece | Tier 2 Normal |
|---|---|---|---|---|---|---|
| Spada tier 1, attacco | 39 | 40,6 | 42,6 | 44,6 | **46,6** | 47 |
| Giacca di cuoio tier 1, vita | 100 | 108 | 118 | 128 | **138** | 140 |

*   Così un Masterpiece resta sotto il tier dopo **con qualunque oggetto**, anche quelli aggiunti in
    futuro. Con una percentuale fissa, uguale per tutti, su alcuni pezzi lo supererebbe.
*   Il tier 3 non ha un tier dopo. Usa la differenza fra il 2 e il 3: una Spada va da 57 a 66,5, una
    Giacca di cuoio da 190 a 237,5.
*   Cambiano solo le statistiche dell'oggetto. Spell, attese, mana e penetrazione restano uguali.
*   Oreste e i nemici danno sempre oggetti Normal. Oreste è gratis: con la rarità a caso basterebbe
    creare finché non esce un Masterpiece, e le prove non sarebbero più alla pari.
*   Il bordo oro oggi indica la casella selezionata. La selezione diventa bianca.

### La durabilità

**Quando scende.** A tempo, mentre si combatte davvero. Ogni minuto in cui si colpisce qualcuno,
l'arma perde lo 0,15%. Ogni minuto in cui si viene colpiti, lo perde ogni pezzo di armatura indossato.
Contare i colpi punirebbe le armi veloci e le spell ad area, che ne danno molti di più.

| Da 100% a… | Dopo |
|---|---|
| 15%, la runa si rompe | Circa 9 ore e mezza di combattimento |
| 1%, non si usa più | Circa 11 ore |

In arena non scende niente.

**Che cosa succede**

| Durabilità | Arma con la runa | Arma senza runa, arma di oggi, armatura |
|---|---|---|
| Da 100% a 15% | Funziona del tutto | Funziona del tutto |
| Sotto il 15% | **La runa è distrutta.** L'arma ha le stesse spell, con gli effetti di [Senza runa](#senza-runa) | Funziona del tutto |
| 1% | Si può tenere in mano ma non fa niente: né attacco, né spell, né statistiche | Lo stesso. Un'armatura non dà difese né spell |

*   La runa si rompe **per sempre**. Recuperare durabilità non la riporta indietro: va sostituita da
    Selce. L'icona spaccata resta sull'arma finché non si cambia.
*   Se si rompe mentre una spell è già partita, quella spell finisce con la runa. La prossima no.
*   Il gioco avvisa a 25%, 15% e 5% con una scritta e con l'icona dell'arma che lampeggia. La barra
    sotto l'icona passa da verde a gialla a rossa.
*   Chi muore in PvP perde già tutto, quindi la durabilità riguarda chi sopravvive.

**Riparare.** Si fa in città da **Martino**, il riparatore, un NPC nuovo. Si paga in Gold e l'oggetto torna
al 100%. Vale per tutte le armi e le armature.

| Quando si ripara | Durabilità | Runa |
|---|---|---|
| Dal 15% in su | Torna al 100% | Resta buona |
| Sotto il 15% | Torna al 100% | **Resta distrutta.** L'arma funziona come senza runa, finché Selce non la sostituisce |

| Tier | Da 1% a 100% | Con la fee del 10% |
|---|---|---|
| 1 | 100 Gold | 110 Gold |
| 2 | 200 Gold | 220 Gold |
| 3 | 400 Gold | 440 Gold |

*   Si paga solo la parte che manca, **più una fee del 10%**. Una Spada 2 al 50% costa 102 Gold più 11 di
    fee: 113. Prezzo e fee si arrotondano per eccesso, come nel mercato.
*   La fee è una percentuale scritta nella scheda dell'NPC. Un riparatore in un'altra città può averne
    una diversa.
*   Prima di pagare, la finestra mostra prezzo, fee e totale su righe separate, e dice se la runa è salva
    o già distrutta.
*   Prezzo e fee escono dal gioco, come le fee del mercato.
*   Riparare e sostituire la runa sono due cose separate, con due prezzi. Selce non ripara.
*   **Sotto il 15% non si può mettere una runa**, né da soli né da Selce: si romperebbe subito. Il gioco
    dice di riparare prima.

### Comprare, incastonare e cambiare la runa

**Le rune si comprano da Agata**, mercante di rune, un NPC nuovo in città. È l'unico modo di averne una
nuova: non si creano e i nemici non le lasciano.

*   Tutte le rune costano **300 Gold**. Con prezzi diversi la più economica sembrerebbe la peggiore.
*   Ne ha sempre quante ne servono. Vende soltanto: non ricompra le rune.
*   La finestra mostra le tre rune in grande, ognuna con il suo sigillo e il suo ruolo. Scegliendone una
    si vede che cosa farebbero le tre spell dell'arma che si ha in mano.
*   Una runa comprata sta nella borsa. Si può mettere nel deposito, vendere al mercato o perdere
    morendo, come gli altri oggetti.

Un goblin lascia in media 6 Gold, quindi una runa vale circa 50 goblin. Un personaggio nuovo parte con
1000 Gold e può comprarne subito una.

I tre NPC nuovi stanno vicini, perché spesso servono uno dopo l'altro:

| NPC | Che cosa fa |
|---|---|
| **Agata** | Vende le rune |
| **Selce** | Cambia la runa di un'arma, distruggendo la vecchia |
| **Martino** | Ripara armi e armature |

**La prima runa si mette da soli.** Si trascina la runa sull'arma, nella borsa, fuori dal
combattimento. Si apre una finestra uguale a quella di Selce, senza la parte sinistra e senza prezzo.

**Per cambiarla serve Selce**, custode delle rune, un NPC nuovo in città.

![La finestra di Selce](design_draft_immagini/npc.png)

*   **A sinistra** la runa di adesso, già spaccata, con scritto in rosso «Si distrugge».
*   **Al centro** l'arma sul sigillo della runa nuova: si vede già come sarà.
*   **A destra** la runa nuova. Si sceglie fra quelle che si hanno nella borsa.
*   **Sotto** le tre spell con il valore di prima e quello di dopo. Il disegno ne mostra una.
*   **Per confermare si tiene premuto** il bottone per un secondo. Un clic distratto non può
    distruggere una runa.
*   **Poi:** la runa vecchia si sbriciola, quella nuova scivola nell'arma, un lampo del suo colore
    attraversa la finestra e il sigillo si accende.

| Tier dell'arma | Selce chiede |
|---|---|
| 1 | 150 Gold |
| 2 | 300 Gold |
| 3 | 600 Gold |

La runa nuova la porta il giocatore, dopo averla comprata da Agata. Cambiare la runa di un'arma di tier 2
costa quindi 600 Gold in tutto: 300 per la runa e 300 per Selce. Il server controlla tutto insieme, cioè
distanza da Selce, Gold, runa nella borsa e arma. Poi toglie Gold e runa e cambia l'arma in un
passaggio solo. Se manca qualcosa non succede niente. I Gold pagati escono dal gioco.

**Dipende dal [mercato](../../docs/designs/mercato.md)**, perché i Gold nascono lì. Senza Gold non si può avere
nessuna runa, quindi le armi nuove si possono provare solo dopo.

### Ispezionare una persona

![La finestra appena aperta](design_draft_immagini/inspect-closed.png)

Si sceglie la persona e si preme il suo ritratto. Il clic normale su un nemico resta l'attacco: se
aprisse una finestra, in combattimento si aprirebbe di continuo.

*   La finestra sta **al centro**, con il personaggio in mezzo e l'equipaggiamento attorno.
*   L'arma è più grande degli altri pezzi e porta la runa sull'angolo. Una striscia in alto ha il colore
    della runa. Il bordo di ogni pezzo dice la rarità.
*   **Sul bordo sinistro** c'è un bottone piccolo, con il simbolo della runa e una freccia. La runa si
    riconosce quindi anche a pannello chiuso.

Cliccando il bottone, il pannello delle spell esce verso sinistra:

![La finestra con il pannello delle spell aperto](design_draft_immagini/inspect-open.png)

*   **In alto** l'arma sul suo sigillo, il nome della runa a caratteri grandi e il ruolo: Danno, Tank o
    Cura. È la prima cosa che si legge.
*   **Sotto** le sei spell scelte, da Q a F. Q, W ed E hanno il bordo e il simbolo della runa, perché
    dipendono da lei. R, D e F no, perché vengono dalle armature.
*   Il gioco ricorda se l'ultima volta il pannello era aperto o chiuso.

| Chi si guarda | Che cosa si vede |
|---|---|
| Ha una runa distrutta | Sigillo grigio e spaccato, con scritto «Runa distrutta» |
| Non ha una runa | Sigillo grigio e vuoto, con scritto «Senza runa» |
| Ha un'arma di oggi | Nessun sigillo, e le sue spell |
| È un mostro o un boss | Niente equipaggiamento, solo le sue spell |

Oggi il gioco non manda a nessuno l'equipaggiamento degli altri. Il server lo manda quando lo si chiede,
solo se la persona è visibile sullo schermo, al massimo due volte al secondo. **Non** manda borsa,
Gold, attese e durabilità precisa. La finestra non ferma il personaggio e si chiude con Esc.

## Alternatives Considered

*   **Rune create con i materiali, lasciate dai nemici, o fatte con frammenti.** Rejected by author: per
    ora si comprano da un NPC. Si può riprendere in seguito.
*   **Bruna ripara gli oggetti.** Rejected by author: serve un NPC apposta.
*   **La durabilità torna solo cambiando la runa.** Rejected by author: si ripara a parte, e una runa
    distrutta resta distrutta. Armature e armi senza runa si sarebbero dovute buttare.
*   **Selce si paga in materiali.** Rejected by author: solo Gold, per ora.
*   **Furore o una spell delle armature come interruttore**, invece di Alone. Furore perderebbe il
    momento in cui accenderlo. Una spell nuova delle armature ne toglierebbe una delle tre del pezzo.

*   **Gli effetti nel file della runa.** Un file per runa, con i suoi 24 effetti. Rejected by author:
    ogni spell deve contenere tutto. Per capirne una bisognerebbe aprire quattro file.
*   **Un file per ogni coppia di spell e runa.** Rejected by author: stesso motivo. Sarebbero 72 file
    piccoli, scomodi da confrontare mentre si equilibra.
*   **Lo scudo dopo le difese, come oggi.** Rejected by author: lo scudo varrebbe di più addosso a chi
    ha già molte difese, e non sarebbe diverso da vita in più.
*   **Senza runa, solo l'attacco automatico.** Rejected by author: chi comincia, o non ha ancora una
    runa, resterebbe senza spell.
*   **L'NPC restituisce la vecchia runa.** Rejected by author: le rune si accumulerebbero, e dopo
    qualche mese nessuno ne cercherebbe di nuove.
*   **Scrivere tutto in `impl Action`, senza campi.** Il segno a terra e la scheda non saprebbero che
    cosa fa la spell, e nemici e boss non saprebbero quando usarla. Per questo ciò che si ripete è un
    campo, e il codice resta per i casi unici.

## Punti deboli

Sono i punti in cui le decisioni prese si scontrano tra loro o con il gioco di oggi.

1.  **Sei armi non possono sostituirne trentasei.** Se vincono le nuove, cancellare subito le
    vecchie lascia il gioco con tre rami. Si può cancellare solo dopo aver aggiunto altri rami.
    Il confronto giusto è con cinque armi di oggi: Spada, Arco, Bastone di fuoco, Bastone
    sacro e Mazza.
2.  **Una sola runa fa danno.** In un gruppo grande la maggior parte avrà Fire. Chi fa danno
    sceglie solo l'arma, finché non arriva una seconda runa di quel tipo.
3.  **Le parti fisse tolgono peso a Pietra.** Mareggiata raduna e Morsa stordisce anche con Fire.
    Un gruppo di sole Fire può quindi radunare, bloccare e uccidere senza nessuna Pietra. Se
    succede, si accorcia la parte fissa o si abbassano i danni di Fire su queste due E.
4.  **Mareggiata più Morsa può essere imbattibile.** Dal via all'esplosione passa poco più di un
    secondo. Chi viene preso non può fare quasi niente, quindi la difesa è accorgersene prima.
    Il segno a terra della Mareggiata deve vedersi bene.
5.  **Cataclisma arriva fuori schermo.** Con due punti copre fino a 12 caselle. Chi viene colpito
    può non vedere chi lancia, ma vede sempre il segno a terra.
6.  **Freccia che attraversa è una Q molto forte in 50 contro 50.** Fa 50 danni a 4 persone ogni
    1,2 secondi, camminando. Il massimo di 4 è il primo valore da abbassare.
7.  **I valori non sono ancora provati.** Partono da quelli delle armi di oggi. Il limite di
    quattro Cataclismi per abbattere una persona è un obiettivo da verificare con i test.
8.  **I rallentamenti oggi non hanno un freno.** Il limite di 6 secondi su 10 richiede una
    regola nuova, da applicare senza cambiare le armi di oggi.
9.  **Holy da sola uccide piano.** Se un duello con Holy non finisce mai, nessuno la porta nel
    mondo aperto.
10. **I colori dicono già altro.** Oggi un'area nemica che fa male è tutta rossa, vicina
    all'arancione di Fire. Bordo e simbolo li separano, ma va provato in una mischia. Il
    marrone di Pietra si vede poco sul terreno: gli serve un contorno chiaro.
11. **«Niente cambi prima dello scontro» si aggira portando due armi.** Oggi il cambio è
    vietato solo mentre si combatte. Con il full loot chi porta due armi rischia di perderle
    entrambe. Se basta come freno, non serve altro.
12. **Chi vince trova spesso la runa sbagliata.** Per usare quell'arma deve comprare
    un'altra runa e pagare Selce, perché quella dentro viene distrutta: 450 Gold per un'arma di tier 1.
    Se il prezzo è troppo alto, le armi prese ai nemici si buttano e nessuno prova una runa diversa.
13. **Cancellare le armi di oggi non è solo togliere una cartella.** Una ventina delle loro
    spell le usano anche goblin, drago, sciamano e maschere. Inoltre il server rifiuta
    l'accesso a chi possiede un oggetto che non esiste più. Prima di cancellare bisogna
    spostare quelle spell e convertire gli oggetti salvati.
14. **Le spell delle armature cambiano per tutti.** Le usano anche le armi di oggi, quindi il
    confronto resta giusto, ma le armi vecchie non si provano più nelle condizioni di prima. Anche
    drago e dungeon sono equilibrati con le spell attuali, e vanno riprovati.
15. **Purificazione contro Morsa chiede riflessi molto rapidi.** Fra lo stordimento e l'esplosione
    passano 0,3 secondi. Chi non se l'aspetta la usa tardi, e la rete la ritarda ancora.
16. **Cerchio di protezione può decidere uno scontro da solo.** Messo prima di un Clap, annulla
    Mareggiata e Morsa per dieci persone. L'attaccante deve quindi farlo sprecare, o aspettare 5
    secondi. Se nessuno riesce più a fare un Clap, il primo valore da abbassare è la durata.
17. **La stoffa perde il modo di salvarsi da sola.** Muro di vento prende il posto di Crisalide.
    Chi cura e viene preso di mira dipende dai compagni, o dalle sue scarpe.
18. **Muro di vento blocca un passaggio stretto.** In un corridoio di dungeon largo meno di 5 nessun
    nemico passa a piedi. Tre persone a turno lo chiudono per 12 secondi su 30.
19. **Gli scudi di oggi si indeboliscono tutti insieme.** Con la regola nuova uno Scudo da 130 su chi
    ha 50 di difesa protegge come 87 punti di vita. Bastone sacro, Bastone di gelo e i nemici che
    li usano vanno riprovati, e forse alzati.
20. **La penetrazione rende più forte chi colpisce già più forte.** Contro la stoffa non serve quasi
    a niente. Contro le piastre pesa molto, e le piastre sono la prima fila. Per questo si ferma al
    20% e le armi che prendono molte persone non ne hanno.
21. **Una Flamberga senza runa raduna come le altre.** Fa pochi danni, ma a un gruppo serve per
    radunare. Con il full loot costa meno perderla, quindi un gruppo può portarne tante senza runa.
    Se succede, senza runa Mareggiata tira solo per metà strada.
22. **`Action` può nascondere l'equilibrio nel codice.** I numeri scritti lì non compaiono da soli
    nella scheda, e `note` può restare vecchia quando cambiano. Se tre spell scrivono lo stesso
    codice, quella cosa deve diventare un campo.
23. **Le Torce dopo un Clap fanno molto male.** Cinque persone nel mucchio prendono i danni di una
    sola Torcia, ma tutte insieme e senza che chi attacca faccia altro. Raggio e durata sono i primi
    valori da abbassare.
24. **Tante aure pesano sul server.** Con cento persone, ogni Torcia cerca due volte al secondo chi
    le sta vicino. Va misurato nella prova da 50 contro 50, insieme a `on_channel`.
25. **Una spell che resta accesa non ha risposta.** Se nessuno può toglierla, l'unico modo di
    contrastarla è abbattere chi la usa o aspettare che finisca il mana. Per questo deve valere poco
    in ogni momento, e non può mai dare immunità ai controlli.
26. **L'attesa sul tasto punisce chi prova le spell.** Chi vuole provare tutte le E deve aspettare 35
    secondi fra una e l'altra. Se dà fastidio, si può azzerare in città, dove non si combatte.
27. **Il 50 contro 50 si proverà con persone finte.** Misurano il server e i numeri, non se
    ci si diverte. Per quello servono persone vere, anche solo in 5 contro 5 o 10 contro 10.
28. **La rarità conta di più dove conta già di più.** Un Masterpiece di tier 3 dà il 17% di attacco o il
    25% di vita del pezzo in più di uno Normal. In arena due persone di tier 3 possono quindi non
    essere alla pari. Gli obiettivi di equilibrio di questa bozza valgono solo per oggetti Normal.
29. **Con il full loot un Masterpiece può restare nel deposito.** Ne esce uno su cento e si perde alla
    prima morte in PvP. Se nessuno li usa, si alza la probabilità.
30. **La runa si rompe a metà di uno scontro.** Chi cura con Holy passa di colpo da curare a ferire
    poco. È voluto, ma dopo tre avvisi deve sembrare una dimenticanza e non un errore del gioco.
31. **Un'arma consumata si può vendere.** La scheda del mercato deve mostrare durabilità, runa distrutta
    e rarità. Oggi il mercato tratta tutte le Spade 2 come uguali: con questi dati non lo sono più, e
    gli ordini di acquisto vanno rivisti.
32. **Se i Gold tardano si blocca tutto.** Senza, non si può comprare, cambiare o sostituire una runa, né
    riparare. Il mercato va pubblicato prima o insieme.
33. **Ispezionare toglie la sorpresa.** Prima di uno scontro si conoscono tutte le spell dell'altro.
    È ciò che si vuole, ma premia chi clicca in fretta. Forma e colore devono bastare a chi non lo fa.
34. **Chi ripara spesso non consuma mai una runa.** Ripara e non torna più da Agata, quindi le rune
    tolgono pochi Gold dal gioco. Se succede, il primo valore da cambiare è la velocità con cui scende
    la durabilità.
35. **Una runa non è mai un ritrovamento.** Agata le vende tutte, sempre, a prezzo fisso. Nessuno sarà
    contento di trovarne una, e al mercato non può valere più di 300 Gold. In cambio chiunque può
    provarle tutte.
36. **Una fee fissa su un NPC solo è un prezzo più alto.** Prezzo e fee escono entrambi dal gioco, quindi
    100 più 10 o 110 è uguale. La fee serve davvero quando ci saranno più riparatori fra cui scegliere.

## Open Questions

Nessuna sulle regole del gioco. I valori sono proposte, da regolare giocando.

## Critical User Journeys (CUJs)

### CUJ 1: La prima arma con la runa

*   **Given**: Anna è appena arrivata in città, con 1000 Gold e una borsa vuota.
*   **When**: Crea una Verga da Oreste e compra una runa Holy da Agata. Trascina la runa sull'arma e
    conferma.
*   **Then**: Le restano 700 Gold e la runa sparisce dalla borsa. L'arma prende il colore di Holy, e la sua scheda
    mostra tre spell che curano.

### CUJ 2: La stessa arma, due ruoli

*   **Given**: Anna e Bruno hanno una Verga. Quella di Anna ha Holy, quella di Bruno ha Fire.
*   **When**: Lanciano entrambi Cataclisma, con gli stessi due punti.
*   **Then**: Le due strisce hanno la stessa misura e la stessa durata. Quella di Bruno ferisce i
    nemici e lascia fuoco, quella di Anna cura gli alleati e lascia luce. Colore e simbolo sono
    diversi già sul segno a terra.

### CUJ 3: Un ripensamento

*   **Given**: Bruno ha incastonato Fire e ora vuole Pietra.
*   **When**: Trascina Pietra sull'arma mentre è fuori città.
*   **Then**: Il gioco rifiuta e spiega che serve Selce. Pietra resta nella borsa.
*   **When**: Va da Selce con un'arma di tier 2 e 1.240 Gold, sceglie Pietra e lascia il bottone troppo
    presto. Poi lo tiene premuto per un secondo.
*   **Then**: La prima volta non succede niente. La seconda l'arma ha Pietra, Bruno ha 940 Gold, e
    nella borsa non c'è nessuna delle due rune. Prima di confermare ha letto che Fire si distrugge.

### CUJ 3b: Un'arma troppo usata

*   **Given**: La Verga di Anna ha Holy ed è al 15,1%.
*   **When**: Continua a combattere e scende sotto il 15%.
*   **Then**: Legge che la runa è distrutta. L'icona diventa grigia e spaccata, e Cataclisma non cura
    più: ferisce poco, come un'arma senza runa.
*   **When**: Non fa niente e arriva all'1%.
*   **Then**: L'arma resta in mano ma non attacca, non ha spell e non dà statistiche.
*   **When**: Va da Selce con una runa Holy nuova. Poi ripara la Verga da Martino e torna da Selce.
*   **Then**: La prima volta Selce rifiuta e le dice di riparare. Dopo la riparazione l'arma è al 100% ma
    funziona ancora come senza runa. Solo con la runa nuova Cataclisma torna a curare.

### CUJ 3c: Un Masterpiece

*   **Given**: Bruno crea una Spada di tier 1 da Bruna ed esce un Masterpiece.
*   **When**: La confronta con una Spada Normal di tier 2.
*   **Then**: La sua ha 46,6 di attacco, l'altra 47. Il bordo è oro doppio nella borsa, nel deposito e
    nella finestra di chi lo ispeziona.

### CUJ 4: Capire chi si ha davanti

*   **Given**: Cinque persone affrontano altre cinque.
*   **When**: Anna guarda il gruppo nemico, sceglie una persona e ne preme il ritratto. Poi clicca il
    bottone sul bordo sinistro.
*   **Then**: Dalla forma e dal colore dell'arma riconosce chi cura prima di cliccare. La finestra le
    mostra l'equipaggiamento e la runa. Il bottone apre a sinistra le sei spell scelte.

### CUJ 5: Un Clap riuscito e uno sprecato

*   **Given**: Un gruppo ha una Flamberga, un Pastorale e tre Verghe con Fire. I nemici sono
    sparsi.
*   **When**: La prima volta le Verghe lanciano da sole. La seconda la Flamberga chiama il via con
    Mareggiata, il Pastorale aggiunge Morsa e le Verghe lanciano sul mucchio.
*   **Then**: La prima volta ogni Cataclisma prende una o due persone. La seconda i tre Cataclismi
    attraversano tutti quelli che Mareggiata ha radunato, mentre sono storditi.

### CUJ 5b: Difendersi da un Clap

*   **Given**: Una Flamberga e un Pastorale nemici attaccano cinque persone. Anna ha le scarpe di
    piastre, Bruno la giacca di cuoio, Carla la tunica di stoffa ed è lontana dagli altri.
*   **When**: Anna vede il cono e usa Passo pesante. Bruno preme Controtempo mentre viene
    risucchiato. Carla usa Velo appena arriva Morsa.
*   **Then**: Anna non si sposta. Bruno è stordito, ma Morsa gli fa il 60% di danni in meno.
    Chi è entro 5 caselle da Carla riceve lo Scudo prima dell'esplosione.

### CUJ 5c: Il Cerchio messo in tempo

*   **Given**: Carla vede avvicinarsi una Flamberga. I suoi quattro compagni sono vicini.
*   **When**: Piazza un Cerchio di protezione. Arrivano Mareggiata, Morsa e due Cataclismi. Dieci
    secondi dopo un compagno ne piazza un altro.
*   **Then**: Chi è dentro non viene spostato né stordito, ma subisce i danni, ridotti dalle difese.
    Il secondo Cerchio dà solo le difese: per 15 secondi nessuno torna immune.

### CUJ 5d: Tenere il Muro di vento

*   **Given**: Due Spade inseguono Carla in un passaggio.
*   **When**: Carla si gira e tiene premuto D. La prima Spada cammina contro il muro, la seconda usa
    Fianco. Dopo due secondi Carla lascia il tasto.
*   **Then**: La prima viene respinta di 2 caselle. La seconda passa. Quando Carla lascia il tasto il
    muro sparisce subito.

### CUJ 5e: Scudo e piastre

*   **Given**: Due persone hanno uno Scudo da 100. Una ha 0 di difesa, l'altra 100.
*   **When**: Ricevono lo stesso colpo da 300.
*   **Then**: Lo Scudo ferma 100 a entrambe. Poi la prima perde 200 punti di vita, la seconda 100.

### CUJ 5f: Una freccia che prende forza

*   **Given**: Sei nemici con 0 di difesa sono in fila, e nessuno ha uno Scudo.
*   **When**: Un Arco ricurvo con Fire, tier 1, li attraversa tutti con Freccia del drago.
*   **Then**: Prendono 320, 352, 384, 416, 320 e 320 danni.

### CUJ 5g: Una Torcia nel gruppo

*   **Given**: Quattro nemici camminano vicini. Il primo calpesta una Trappola con Fire.
*   **When**: Resta accanto agli altri per 2 secondi, poi si allontana.
*   **Then**: Per 2 secondi tutti quelli entro 2 caselle da lui prendono 20 danni al secondo. Poi li
    prende solo lui, finché la Torcia finisce o qualcuno usa Purezza.

### CUJ 5h: Un'arma senza runa

*   **Given**: Anna ha appena creato una Verga e non ha rune.
*   **When**: Lancia Cataclisma su un goblin.
*   **Then**: La striscia è grigia e fa 125 danni. La scheda della Verga dice che non ha una runa e
    mostra che cosa farebbe con ognuna delle tre.

### CUJ 5i: Una spell accesa contro Ruggito

*   **Given**: Bruno ha Alone acceso e lo Scudo di un compagno. Un nemico è entro 4 caselle.
*   **When**: Il nemico usa Ruggito. Poi Bruno cambia arma, fuori dal combattimento.
*   **Then**: Ruggito toglie lo Scudo, ma Alone resta acceso. Si spegne quando Bruno cambia arma, e
    l'attesa parte in quel momento.

### CUJ 5l: Cambiare spell non azzera l'attesa

*   **Given**: Anna è fuori dal combattimento, con Onda sulla W. Onda ha 12 secondi di attesa.
*   **When**: Usa Onda. Dopo 2 secondi mette Fianco sulla W, poi prende un'altra arma.
*   **Then**: La W aspetta i 10 secondi rimasti, sia con Fianco sia con la spell dell'altra arma.

### CUJ 5m: Stordire chi canalizza

*   **Given**: Due persone canalizzano: una con una spell interrompibile che agisce alla fine, l'altra
    con Turbine.
*   **When**: Entrambe vengono stordite a metà.
*   **Then**: La prima si interrompe e non fa niente. La seconda resta stordita, ma i colpi di Turbine
    continuano.

### CUJ 6: Una ritirata di gruppo

*   **Given**: Cinque persone si ritirano in campo aperto, inseguite da cinque. Hanno tre Archi
    e due Staffe, con rune diverse.
*   **When**: Fanno a turno: uno alza la Barriera, uno respinge con Ventaglio, uno salta
    indietro. Gli altri colpiscono camminando.
*   **Then**: Restano fuori portata per almeno 20 secondi. Se lanciano tutto insieme, dopo pochi
    secondi non hanno più niente e le Spade nemiche li raggiungono.

### CUJ 7: Cinquanta contro cinquanta

*   **Given**: Cento persone, vere o finte, sono in arena con armi e rune miste.
*   **When**: I due gruppi si scontrano nello stesso punto.
*   **Then**: Server e gioco restano nei limiti misurabili. Una persona nel mezzo vede quali aree
    sono nemiche, e nessuno resta rallentato o bloccato oltre i limiti.

### CUJ 8: Confrontare i due tipi

*   **Given**: Anna ha un Bastone sacro di oggi e un Pastorale con Holy, dello stesso tier.
*   **When**: Gioca una battaglia in arena con il primo e una con il secondo.
*   **Then**: Entrambe funzionano nella stessa arena, contro avversari con armi di tutti e due i
    tipi.

### CUJ 9: Cancellare il tipo che ha perso

*   **Given**: L'autore ha scelto. Alcuni personaggi hanno ancora armi del tipo da togliere,
    nella borsa, in mano e nel deposito.
*   **When**: Segue la lista di cancellazione e riavvia il server.
*   **Then**: Il gioco si compila e i test passano. Tutti i personaggi riescono a entrare, e al
    posto delle armi tolte trovano ciò che la lista prevede. I nemici combattono come prima.
