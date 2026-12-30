## Alternatives Considered

> **BLUF:** Consiglio cuoio e pergamena, disegnati in pixel art: è la strada più
> vicina ad Albion e la più leggibile dentro le finestre. Costa un po' di più della
> versione scura, perché i colori dei testi vanno rifatti per il fondo chiaro.

### Aspetto

| | A. Cuoio e pergamena | B. Ferro e notte |
|---|---|---|
| Fondo | Carta chiara, testo scuro | Notte viola, testo chiaro |
| Cornice | Cuoio, filo di metallo, borchie d'oro | Ferro, filo di rame, borchie di rame |
| Vicino ad Albion | Sì | Poco |
| Rispetto a oggi | Cambia molto | Stessi colori, più ricchi |
| Rischio | Vita, buff, tier e squadre hanno colori pensati per il buio: vanno scelti di nuovo | Di notte e nei dungeon finestre e mondo si confondono |

Consigliata: **A**.

### Come disegnare le cornici

1. **Immagini a nove pezzi dentro l'atlas.** Gli angoli restano interi e i lati si
   allungano. Pixel art vera, colori presi dalla palette del gioco, disegnata da
   `tools/atlas` come tutto il resto. **Consigliata.**
2. **Solo bordi, ombre e sfumature di Bevy.** Più veloce, ma resta un aspetto da
   pagina web e non da pixel art.
3. **Finestre intere dipinte a mano.** Il risultato più ricco, ma ogni misura
   diversa vuole la sua immagine, e molte finestre si adattano allo schermo.

### In che ordine

1. **Prima le parti comuni, poi una finestra alla volta.** Dopo la prima finestra
   si guarda insieme e si corregge, prima di toccare le altre. **Consigliata.**
2. **Tutto in un colpo.** Se una scelta non piace, si rifà in tutte le finestre.
