## Alternatives Considered

> **BLUF:** Consiglio la città al centro del mondo, disegnata a mano con le lettere
> come i dungeon, e il resto del mondo generato attorno a luoghi fissi scelti da noi.
> Dà una città curata senza dover disegnare a mano mezzo milione di caselle. Costa
> nuova grafica e il ritorno in città di tutti i personaggi salvati.

---

### 1. Dove sta la città

| | A. Al centro (consigliata) | B. Sul bordo ovest, come oggi |
|---|---|---|
| Uscite | Quattro porte verso quattro zone diverse | Il mondo è tutto da una parte |
| Strada fino al drago | Circa 400 caselle in linea d'aria, 100 secondi a piedi | Circa 630 caselle, 160 secondi a piedi |
| Spazio | Quanto serve | Il centro è a 28 caselle dal bordo: una città grande non ci sta |
| Difficoltà | Cresce allontanandosi, in ogni direzione | Cresce solo verso est |

### 2. Come si disegna la città

| | A. Con le lettere, come i dungeon (consigliata) | B. Coordinate nel codice, come oggi | C. Editor esterno (Tiled) |
|---|---|---|---|
| Si vede la forma mentre si lavora | Sì | No | Sì, meglio di tutti |
| Errori | Il gioco non compila | Li trovano i test | Serve un controllo nuovo |
| Lavoro in più | Poco: il sistema esiste | Nessuno | Lettore dei file e programma da imparare |

Gli edifici grandi sono una lettera sola nel punto in cui poggiano. Quanto spazio
occupano lo dice la scheda dell'edificio.

### 3. Come si fa il resto del mondo

| | A. Generato attorno a punti fissi (consigliata) | B. Tutto disegnato a mano |
|---|---|---|
| Caselle da disegnare | Città e luoghi speciali | 495.616 |
| Strade, zone, luoghi | Li decidiamo noi | Li decidiamo noi |
| Alberi, rocce, colline | Li mette il codice | A mano |

### 4. Come si registrano edifici e luoghi

| | A. Elenco a parte (consigliata) | B. Dentro ogni casella |
|---|---|---|
| Memoria | Quasi niente | Le caselle raddoppiano: circa 2,4 MB in più |
| Perché | La casella dice solo «bloccata», come per le case di oggi | I 16 bit della casella sono tutti usati e le decorazioni sono già 15 su 15 |

### 5. Alture grandi e buche

Deciso con l'utente: al massimo 2 piani sopra la pianura e 2 sotto, più larghe di
oggi.

Oggi i 3 bit dell'altezza contano i passi, da 0 a 7, e non scendono sotto lo zero.

Con acqua e biomi nuovi le caselle vanno comunque allargate, vedi il punto 8: anche
l'altezza trova posto lì.

### 6. La mappa grande con M

| | A. Immagine più fine con icone e nomi sopra (consigliata) | B. Solo un'immagine enorme |
|---|---|---|
| Memoria | Circa 16 MB, contro i 4 di oggi | Circa 63 MB |
| Da vicino | Icone e nomi restano nitidi | Si vedono i quadretti |

### 7. Entrare negli edifici

| | A. Interno nel punto vero, il tetto sparisce (consigliata) | B. Interno in un posto a parte, come i dungeon |
|---|---|---|
| Caricamento | Nessuno | Uno spostamento, anche se breve |
| Chi è fuori | Vede entrare e uscire le persone | Le vede sparire |
| Dimensioni | L'edificio è grande quanto il suo interno: almeno 7x7 caselle | Piccolo fuori, grande dentro |
| Piani superiori | No: ogni casella ha una sola altezza | Sì |

Il castello può usare A per il piano terra e, un giorno, B per i piani superiori.

### 8. Acqua, biomi e decorazioni nuove

Una casella tiene 4 biomi, 4 terreni e 15 decorazioni: sono tutti occupati.

| | A. Caselle da 32 bit invece di 16 (consigliata) | B. Elenchi a parte per acqua e biomi |
|---|---|---|
| Memoria | Circa 2,4 MB in più: da 3,6 a 5,9 MB | Quasi niente |
| Codice | Un solo posto dove guardare | Ogni regola deve controllare più elenchi |
| Spazio per il futuro | Molto | Poco |

Edifici, rocce giganti e ponti restano in un elenco a parte, come al punto 4, perché
occupano più caselle.

### 9. Eventi

| | A. Punti preparati, scelti a caso (consigliata) | B. Ovunque a caso |
|---|---|---|
| Spazio per combattere | Garantito | Può capitare tra alberi e pareti |
| Sorpresa | Non si sa quale, né quando | Totale |
| Base esistente | I portali dei dungeon funzionano già così | Nessuna |

### 10. Camminare tra gli alberi

Oggi nel bosco fitto è bloccato circa il 18% delle caselle. Ogni albero blocca la
casella intera, e il personaggio va dritto: aggira da solo un ostacolo di una casella,
due alberi vicini lo fermano.

| | A. Alberi ovunque ma distanziati, ostacolo grande come il tronco (scelta) | B. Boschetti e radure (scartata dall'utente) | C. Il personaggio trova la strada da solo, sempre |
|---|---|---|---|
| Zigzag | Quasi sparito | Quasi sparito | Sparito |
| Aspetto del bosco | Fitto dappertutto | Mucchi e vuoti | Uguale a oggi |
| Muri e pareti | Ci si ferma, come deciso il 26 dicembre | Ci si ferma | Si aggirano da soli: annulla quella decisione |

Simulazione fuori dal gioco, 800 clic a 14 caselle di distanza, con le regole di
cammino di oggi:

| | Alberi per casella | Clic arrivati in fondo |
|---|---|---|
| Oggi | 0,19 | 11% |
| Oggi, con ostacolo grande come il tronco | 0,19 | 76% |
| Alberi distanziati, almeno 1,75 caselle tra i tronchi | 0,15 | 99% |

Nella simulazione gli alberi stanno in punti qualsiasi. Nel gioco c'è un albero per
casella, spostato al massimo di 0,12 dal centro: la distanza va riprovata con questa
regola.

Con gli alberi di oggi nel punto in cui sono disegnati e tronco di raggio 0,18, i clic
che arrivano passano dal 12% all'83% nel bosco fitto e dal 50% al 95% in quello rado.

### 11. Guadi

Tratti larghi almeno 10 caselle, con sabbia alta e acqua bassa. Si cammina un po' più
piano. A differenza di un ponte, non basta un gruppo di giocatori per chiuderli.

### 12. Vento e animali

Farfalle, uccelli, foglie, vento, pesci, conigli e volpi si disegnano solo sul computer
del giocatore: niente da mandare in rete e niente da colpire.

Capre, cervi, cinghiali, lupi e orsi sono creature vere, gestite dal server come i
nemici di oggi.

| | A. Un corpo per animale, varianti con colore, misura e forza diversi (consigliata) | B. Ogni variante disegnata da capo |
|---|---|---|
| Lavoro | 5 corpi grandi per circa 16 varianti | 16 corpi |
| Differenze | Colore, misura, corna, comportamento | Anche la forma |

Nelle Terre Desolate: scorpioni, volpi del deserto e capre del deserto. Lo scorpione è un
corpo nuovo, le altre due sono varianti.

### 12b. Terre Desolate

Chiesto dall'utente: un deserto tipo wastelands. Sta a sud-est, tra Prati di Brina, Terra
Bruciata e Palude Sommersa. Dune, terra spaccata, rocce rosse, cactus, ossa, lo scheletro
del drago e qualche oasi. I biomi diventano 8: nelle caselle da 32 bit bastano 3 bit.

### 13. Ghiaccio

Deciso con l'utente: si scivola.

| | A. Scivolata leggera, si curva tardi di circa una casella (consigliata) | B. Si scivola dritti fino al bordo |
|---|---|---|
| Controllo | Resta al giocatore | Perso finché non ci si ferma |
| Fastidio | Basso, come chiesto | Alto |

Il movimento lo decide il server, quindi lo scivolamento va messo nelle regole comuni
(`crates/rules/src/actors/movement.rs`). Si ferma contro muri, alberi e pareti.
