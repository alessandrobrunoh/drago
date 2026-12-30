import { Page, useTitle } from "../ui/States";
import { Tabs, type Tab } from "../ui/Tabs";
import * as examples from "./examples";
import * as fields from "./fields";
import { Address, Answer, Code, FieldTable, More, Rich } from "./parts";

/** How others can read the data of the game. The same facts are in docs/designs/api.md. */
export function ApiPage() {
  useTitle("API");
  return (
    <Page zone="rocks">
      <div className="window docs">
        <h1>API pubbliche</h1>
        <p>
          Vuoi fare un sito, un bot o un foglio di calcolo sul gioco? Qui trovi i dati della wiki e i prezzi dei
          mercati, gli stessi che usa questo sito. Sono gratis e non serve un account.
        </p>
        <Tabs tabs={tabs} label="Documentazione" param="scheda" />
      </div>
    </Page>
  );
}

const tabs: Tab[] = [
  { key: "inizio", name: "Per iniziare", body: () => <Start /> },
  { key: "wiki", name: "Wiki", body: () => <WikiDocs /> },
  { key: "mercato", name: "Mercato", body: () => <MarketDocs /> },
  { key: "regole", name: "Regole", body: () => <Rules /> },
];

function Start() {
  return (
    <>
      <h2>Come funziona</h2>
      <p>Chiedi un indirizzo e ricevi i dati in JSON. Tutti gli indirizzi cominciano così:</p>
      <Code label="Indirizzo di base" text={examples.BASE} />
      <p>Per provare, apri <a href={`${examples.BASE}/wiki`}>la wiki in JSON</a> nel browser, oppure scrivi in un terminale:</p>
      <Code label="Prima richiesta" text={examples.CURL} />

      <h2>Gli indirizzi</h2>
      <p>Sono quattro.</p>
      <ul className="addresses">
        <li><Address path="/wiki" /><p>Tutto quello che c'è nel gioco: oggetti, abilità, nemici, dungeon.</p></li>
        <li><Address path="/market/{mercato}" /><p>I prezzi di un mercato, un oggetto per riga.</p></li>
        <li><Address path="/market/{mercato}/{oggetto}" /><p>Offerte, richieste e ultime vendite di un oggetto.</p></li>
        <li><Address path="/market/{mercato}/{oggetto}/history" /><p>Le vendite di un oggetto nel tempo, per fare un grafico.</p></li>
      </ul>

      <h2>Dal nome al prezzo</h2>
      <p>
        Ogni cosa ha una <code>key</code>, un nome in inglese che non cambia: la Sciabola 1 è <code>runic_sabre</code>.
        La trovi nella wiki, e la usi al posto di <code>{"{oggetto}"}</code>. I mercati sono due: <code>market</code> è
        il Mercato, <code>black_market</code> il Mercato nero.
      </p>
      <Code label="Esempio in JavaScript" text={examples.SCRIPT} />
    </>
  );
}

function WikiDocs() {
  return (
    <>
      <h2>Tutto il gioco in una risposta</h2>
      <Address path="/wiki" open="/wiki" />
      <p>Cambia solo quando esce una versione nuova del gioco: chiedila una volta e tienila.</p>
      <FieldTable label="Campi della wiki" fields={fields.wiki} />
      <Answer label="Esempio, accorciato" value={examples.wiki} />

      <h2>Che cosa c'è in ogni lista</h2>
      <p>Le cose si richiamano tra loro con la <code>key</code>. Apri quella che ti serve.</p>
      <div className="mores">
        <More title="Oggetti: items">
          <FieldTable label="Campi di un oggetto" fields={fields.item} />
          <Answer label="Esempio di oggetto" value={examples.item} />
        </More>
        <More title="Abilità: spells"><FieldTable label="Campi di un'abilità" fields={fields.spell} /></More>
        <More title="Nemici: actors"><FieldTable label="Campi di un nemico" fields={fields.actor} /></More>
        <More title="Rune: runes"><FieldTable label="Campi di una runa" fields={fields.rune} /></More>
        <More title="Effetti: statuses"><FieldTable label="Campi di un effetto" fields={fields.status} /></More>
        <More title="Dungeon: dungeons"><FieldTable label="Campi di un dungeon" fields={fields.dungeon} /></More>
        <More title="Personaggi: npcs"><FieldTable label="Campi di un personaggio" fields={fields.npc} /></More>
        <More title="Mercati: markets"><FieldTable label="Campi di un mercato" fields={fields.market} /></More>
        <More title="Posti, materiali, rarità e categorie">
          <p><Rich text="`slots`, `sources`, `rarities` e `categories` sono fatte tutte così." /></p>
          <FieldTable label="Campi dei nomi" fields={fields.named} />
        </More>
        <More title="Valore: dentro stats"><FieldTable label="Campi di un valore" fields={fields.stat} /></More>
        <More title="Attacco: dentro attack"><FieldTable label="Campi di un attacco" fields={fields.attack} /></More>
      </div>

      <h2>Scaricarla solo se è cambiata</h2>
      <p>
        Ogni risposta ha un <code>ETag</code>. Rimandalo in <code>If-None-Match</code>: se la wiki è la stessa ricevi
        solo lo stato <code>304</code>, senza dati.
      </p>
      <Code label="Richiesta con l'ETag" text={examples.SAVED} />
      <p>In una pagina web non serve: se ne occupa il browser. Se lo scrivi tu da un altro sito, la richiesta viene bloccata.</p>

      <h2>Che cosa manca</h2>
      <p>Il contenuto dei forzieri non c'è. E un'abilità può dare un effetto che la sua descrizione non nomina.</p>
    </>
  );
}

function MarketDocs() {
  return (
    <>
      <p>
        Al posto di <code>{"{mercato}"}</code> metti <code>market</code> o <code>black_market</code>, al posto
        di <code>{"{oggetto}"}</code> la <code>key</code> di un oggetto della wiki. I prezzi sono in Gold, per un pezzo.
        Quelli degli esempi sono inventati.
      </p>

      <h2>Tutti i prezzi</h2>
      <Address path="/market/{mercato}" open="/market/market" />
      <FieldTable label="Campi dei prezzi" fields={fields.overview} />
      <div className="mores">
        <More title="Una riga di items"><FieldTable label="Campi di una riga" fields={fields.summary} /></More>
        <More title="Vendite: dentro day e week"><FieldTable label="Campi delle vendite" fields={fields.sales} /></More>
      </div>
      <Answer label="Esempio con un oggetto" value={examples.overview} />

      <h2>Un oggetto</h2>
      <Address path="/market/{mercato}/{oggetto}" open="/market/market/runic_sabre" />
      <FieldTable label="Campi di un oggetto al mercato" fields={fields.detail} />
      <div className="mores">
        <More title="Offerta: dentro sell"><FieldTable label="Campi di un'offerta" fields={fields.offer} /></More>
      </div>
      <Answer label="Esempio di oggetto al mercato" value={examples.detail} />

      <h2>Le vendite nel tempo</h2>
      <Address path="/market/{mercato}/{oggetto}/history" open="/market/market/runic_sabre/history" />
      <p>Le ore e i giorni senza vendite non ci sono: nel grafico lascia un vuoto.</p>
      <FieldTable label="Campi della storia" fields={fields.history} />
      <div className="mores">
        <More title="Periodo: dentro hours e days"><FieldTable label="Campi di un periodo" fields={fields.bucket} /></More>
      </div>
      <Answer label="Esempio di storia" value={examples.history} />

      <h2>Attento alle medie</h2>
      <p>
        Le vendite passate non dicono rarità, usura e runa del pezzo. Per armi e vestiti le medie mescolano pezzi
        diversi: per confrontarli guarda le offerte di adesso, in <code>sell</code>.
      </p>
    </>
  );
}

function Rules() {
  return (
    <>
      <h2>Quanto puoi chiedere</h2>
      <p>
        Fino a <strong>120 richieste al minuto</strong> da ogni indirizzo IP, contate tutte insieme. Se le superi ricevi
        l'errore <code>429</code>: aspetta un minuto e riprova.
      </p>

      <h2>Ogni quanto cambiano i dati</h2>
      <p>Chiedere più spesso di così dà la stessa risposta.</p>
      <dl className="facts">
        <div><dt>Wiki</dt><dd>con una versione nuova del gioco</dd></div>
        <div><dt>Offerte, richieste e ultime vendite</dt><dd>ogni 5 secondi</dd></div>
        <div><dt>Medie, variazioni e storia</dt><dd>ogni 60 secondi</dd></div>
      </dl>

      <h2>Quando qualcosa va storto</h2>
      <p>Lo stato HTTP dice che cosa è successo. Con questi c'è anche un testo da mostrare:</p>
      <Answer label="Esempio di errore" value={{ error: "Non esiste" }} />
      <table className="fields">
        <caption className="hidden">Errori</caption>
        <thead><tr><th scope="col">Stato</th><th scope="col">Testo</th><th scope="col">Che cosa fare</th></tr></thead>
        <tbody>
          <tr><th scope="row"><code>404</code></th><td className="kind">Non esiste</td><td>Controlla l'indirizzo e le <code>key</code> di mercato e oggetto.</td></tr>
          <tr><th scope="row"><code>429</code></th><td className="kind">Troppe richieste: riprova tra un minuto</td><td>Aspetta, poi chiedi meno spesso.</td></tr>
          <tr><th scope="row"><code>503</code></th><td className="kind">Il mercato non risponde: riprova tra poco</td><td>Riprova tra qualche secondo. La wiki funziona lo stesso.</td></tr>
        </tbody>
      </table>
      <p>Si può solo leggere: ogni metodo diverso da <code>GET</code> riceve <code>405</code>, senza testo.</p>

      <h2>Come sono scritti i dati</h2>
      <ul className="points">
        <li>Un valore che manca è <code>null</code>. Una lista c'è sempre, anche vuota.</li>
        <li>I momenti sono in ora UTC: <code>2026-12-28T18:04:11Z</code>.</li>
        <li>I nomi e le descrizioni sono quelli che si leggono nel gioco. Le <code>key</code> sono in inglese.</li>
        <li>Il <code>v1</code> dell'indirizzo è la versione dell'API. Possono arrivare campi nuovi: ignora quelli che non conosci.</li>
      </ul>

      <h2>Dal tuo sito</h2>
      <p>Puoi chiamare questi indirizzi direttamente da una pagina web: il CORS è aperto a tutti i siti.</p>

      <h2>Quello che non si può leggere</h2>
      <p>
        Chi compra e chi vende non compare mai. Anche gli account sono privati: li può usare solo questo sito.
      </p>
    </>
  );
}
