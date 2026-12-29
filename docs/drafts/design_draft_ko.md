# A terra, morte e resoconto

*   **Author:** Alessandro Bruno
*   **Status:** Draft
*   **Date:** 2026-12-26

--------------------------------------------------------------------------------

## Overview

Chi viene sconfitto da un mostro non muore più: finisce **a terra**. Dopo un po' si rialza da solo, a
meno che un altro giocatore non lo finisca. Chi viene sconfitto da un giocatore muore subito.

Chi muore non rinasce più da solo dopo 3 secondi: deve premere **Rinasci**. Sia a terra sia da morti si
vede che cosa ci ha colpito.

È un lavoro separato dalle [armi con le rune](design_draft_pietre.md): si può fare prima, dopo o senza.

## The Problem

*   **Il KO va distinto dalla morte.** Un errore con un goblin non deve costare
    l'equipaggiamento come una sconfitta contro una persona.
*   **Non si capisce perché si è morti.** Dopo 3 secondi si è già alla partenza. In uno scontro con
    tante persone nessuno sa che cosa l'ha ucciso, e quindi che cosa cambiare.

## Goals

*   L'ultimo colpo di un **mostro** manda a terra. L'ultimo colpo di un **giocatore** uccide.
*   Chi è a terra si rialza da solo dopo **30 secondi**, o dopo **3 minuti** se stava combattendo.
*   Un altro giocatore può finirlo con una canalizzazione, che **qualsiasi danno** interrompe.
*   Chi muore resta sullo schermo della morte finché non preme **Rinasci**.
*   Il resoconto dei danni si vede in tutti e due i casi.

## Non-Goals

*   **Rialzare un compagno.** Non è stato chiesto. Oggi il gruppo può solo difendere chi è a terra.
*   **Trascinare, derubare o curare chi è a terra.**
*   **Cambiare che cosa cade alla morte.** Lo decide [loot.md](../../docs/designs/loot.md).
*   **Mostri che finiscono chi è a terra.**

## Come funziona

```mermaid
flowchart TD
    A["Vita a zero"] --> B{"Di chi è l'ultimo colpo?"}
    B -- "Un giocatore" --> M["Morto"]
    B -- "Un mostro" --> C{"Siamo in arena?"}
    C -- "sì" --> M
    C -- "no" --> D["A terra: 30 secondi o 3 minuti"]
    D -- "Il tempo finisce" --> E["Si rialza lì, con il 30% di vita"]
    D -- "Un giocatore lo finisce" --> M
    M --> R["Preme Rinasci"]
```

### Chi manda a terra e chi uccide

*   Conta **chi ha lanciato** l'ultimo colpo. Bruciatura, trappole, zone e danni riflessi appartengono a
    chi li ha messi: se una persona muore per la Bruciatura di un giocatore, muore davvero.
*   Contano solo gli ultimi punti di vita. Se un giocatore toglie il 90% e un goblin il resto, si
    finisce a terra.
*   In arena si muore sempre, come oggi.

### Quanto si resta a terra

| Nei 10 secondi prima | Tempo |
|---|---|
| Solo mostri | 30 secondi |
| Anche un solo colpo dato o ricevuto **da un altro giocatore** | 3 minuti |

«In combattimento» qui vuol dire **contro un giocatore**. Il gioco oggi considera in combattimento anche
chi si batte con un mostro. Con quella regola chi finisce a terra lo sarebbe sempre, perché un mostro
l'ha appena colpito, e i 30 secondi non varrebbero mai.

Il tempo si decide quando si cade e poi non cambia.

### Mentre si è a terra

*   Non si può fare niente: né camminare, né lanciare, né cambiare equipaggiamento. Si può guardare
    intorno e leggere il resoconto.
*   Colpi, spell e cure non hanno effetto. I mostri smettono di attaccarlo.
*   Tutti gli effetti addosso finiscono, e le spell accese si spengono.
*   Non si perde nessun oggetto.
*   **Chi esce dal gioco resta a terra nel mondo** fino alla fine del tempo, quindi può essere finito.
    Oggi chi si scollega resta 20 secondi: qui basterebbe uscire per salvarsi.
*   Se tutti quelli rimasti nella stanza di un boss sono a terra o morti, il boss torna a vita piena,
    come oggi quando muoiono tutti.

**Quando ci si rialza** si ha il 30% della vita. Per 3 secondi i mostri non attaccano. I giocatori sì.

### Finire una persona

1.  Passando il mouse sopra chi è a terra compare un'**icona con un teschio**, come succede oggi vicino
    a un cavallo. Non compare per i membri del proprio gruppo.
2.  Cliccando, il personaggio cammina fino a lui.
3.  Arrivato, comincia una canalizzazione di **5 secondi**, che tutti vedono sopra la sua testa.
4.  Alla fine la persona a terra muore, e valgono le regole di sempre: gli oggetti cadono.

| Che cosa succede | La canalizzazione |
|---|---|
| Chi finisce prende **qualsiasi danno**, anche fermato da uno Scudo | Si interrompe |
| Si muove, viene spostato, stordito o silenziato | Si interrompe |
| Il tempo a terra scade | La persona si rialza, e la canalizzazione si interrompe |
| Un'altra persona prova a finirlo insieme | Non può: uno alla volta |

Ogni interruzione fa ricominciare da zero. Finire qualcuno conta come combattere contro un giocatore.

### Morti

*   Gli oggetti cadono subito, non quando si preme Rinasci.
*   **Rinasci** si accende dopo 3 secondi, 8 in arena: sono i tempi di oggi. Poi si può aspettare quanto
    si vuole.
*   Si rinasce dove si rinasce oggi.
*   Chi esce dal gioco da morto rientra alla partenza, come oggi.

## Il resoconto

![Lo schermo di chi è a terra](design_draft_immagini/ko.png)

| Parte | Che cosa dice |
|---|---|
| **In alto** | «Sei a terra» con il tempo che manca, oppure «Sei morto» con chi ha dato l'ultimo colpo |
| **Chi ha colpito** | Una riga per persona o mostro, dal danno più alto. Barra, totale e danni di ogni spell |
| **Colpo finale** | Segnato sulla riga giusta |
| **In basso** | Danni subiti, fermati dallo scudo, fermati dalle difese, cure ricevute, danni fatti |
| **Rinasci** | Spento se si è a terra |

*   Si vedono al massimo sei righe. Le altre si sommano in «Altri».
*   Passando il mouse su una spell si leggono nome, numero di colpi e momento di ognuno.
*   Copre dall'inizio dello scontro, al massimo gli ultimi 60 secondi. Uno scontro nuovo comincia dopo
    10 secondi senza colpi.
*   La finestra si può ridurre, per guardare il campo.

Il server tiene i totali per ogni coppia di avversario e spell, non ogni singolo colpo. In 50 contro 50 una
persona può riceverne centinaia. I totali partono solo quando si cade, e solo verso chi è caduto: gli
altri non li vedono.

## Punti deboli

1.  **Il KO non deve attivare il full loot.** Come stabilito in [loot.md](../../docs/designs/loot.md),
    se un mostro mette a terra il giocatore, solo un'esecuzione completata può far cadere gli oggetti.
2.  **Senza altri giocatori vicino non c'è più rischio.** Drago e dungeon si possono ritentare
    all'infinito, pagando 30 secondi ogni volta.
3.  **I boss diventano più facili.** In cinque, chi cade torna in 30 secondi. Se è troppo, il tempo nella
    stanza di un boss può essere più lungo.
4.  **Tre minuti a guardare sono tanti.** Chi è a terra non può nemmeno scegliere di morire. Se pesa, si
    può aggiungere un bottone **Arrenditi**, che uccide e fa cadere gli oggetti.
5.  **Farsi abbattere da un mostro conviene.** Chi sta perdendo contro una persona può correre da un
    goblin: a terra ha ancora una possibilità. I 3 minuti e i 5 secondi per finirlo servono a questo.
6.  **Un amico può proteggere chi è a terra senza rischio.** Basta un colpo ogni 5 secondi a chi prova a
    finirlo. È voluto: per finire qualcuno bisogna prima allontanare i suoi compagni.
7.  **Chi non è nel gruppo ma è amico può finire per sbaglio.** Il clic parte solo sull'icona del
    teschio, e muoversi la interrompe.

## Critical User Journeys (CUJs)

### CUJ 1: Un goblin di troppo

*   **Given**: Anna combatte da sola contro tre goblin. Nessun giocatore l'ha colpita.
*   **When**: La sua vita arriva a zero.
*   **Then**: Finisce a terra. Lo schermo dice 30 secondi e quali goblin l'hanno colpita. Alla fine si
    rialza lì, con il 30% della vita e tutti i suoi oggetti.

### CUJ 2: Finito da un avversario

*   **Given**: Bruno e Luca si stanno battendo. Un goblin dà a Bruno l'ultimo colpo.
*   **When**: Luca passa il mouse su Bruno, clicca il teschio e resta fermo per 5 secondi.
*   **Then**: Bruno era a terra per 3 minuti. Ora è morto, i suoi oggetti cadono e il bottone Rinasci si
    accende dopo 3 secondi.

### CUJ 3: Difendere chi è a terra

*   **Given**: Bruno è a terra e Luca lo sta finendo da 4 secondi.
*   **When**: Marta, nel gruppo di Bruno, colpisce Luca con una freccia.
*   **Then**: La canalizzazione si interrompe. Luca deve ricominciare da zero.

### CUJ 4: Ucciso da un giocatore

*   **Given**: Luca ha messo Bruciatura su Anna, che sta combattendo anche con un goblin.
*   **When**: La Bruciatura le toglie gli ultimi punti di vita.
*   **Then**: Anna è morta, non a terra. Il resoconto segna Bruciatura di Luca come colpo finale. Anna
    resta su quello schermo finché non preme Rinasci.

### CUJ 5: Uscire per salvarsi

*   **Given**: Bruno è a terra da 1 minuto, con 2 minuti rimasti.
*   **When**: Chiude il gioco.
*   **Then**: Il suo personaggio resta a terra per altri 2 minuti, e chiunque può finirlo.
