import { useEffect } from "react";
import { asset } from "../asset";
import { Arena } from "./Arena";
import { Armoury } from "./Armoury";
import { Sprite } from "./Sprite";

// The latest release, not the artifacts of the workflow: those ask for a GitHub
// account and expire.
const DOWNLOADS = "https://github.com/alessandrobrunoh/drago/releases/latest/download";

export function Home() {
  useEffect(() => {
    document.title = "Drago di Cenere, gioco d'azione in pixel art";
  }, []);

  return (
    <>
      <Arena />

      <main id="contenuto">

        <section className="zone ash" aria-labelledby="t-ash">
          <div className="wrap split">
            <div className="text">
              <h2 id="t-ash">Vharok torna ogni 60 secondi</h2>
              <p>Chi lo abbatte apre il suo forziere e porta via le Scaglie di drago. Con cinque scaglie, otto pezzi di rame e quattro di legno chiaro si crea la Lancia del drago, che ha per abilità il suo stesso soffio di fuoco.</p>
              <p>Ogni tanto nel forziere c'è anche un suo cucciolo, da cavalcare.</p>
            </div>
            <div className="recipe" role="img" aria-label="Cinque Scaglie di drago, otto pezzi di rame e quattro di legno chiaro diventano la Lancia del drago">
              <span className="slot"><img src={asset("item-DragonScale.png")} alt="" /><b>5</b></span>
              <span className="slot"><img src={asset("item-Copper.png")} alt="" /><b>8</b></span>
              <span className="slot"><img src={asset("item-LightWood.png")} alt="" /><b>4</b></span>
              <span className="slot big"><img src={asset("item-DragonSpear.png")} alt="" /></span>
            </div>
          </div>
          <div className="wrap">
            <h3>Cosa rischi quando cadi</h3>
            <dl className="risks">
              <div><dt>Ti stende un mostro</dt><dd>Resti a terra qualche secondo, poi ti rialzi con tutto quello che avevi.</dd></div>
              <div><dt>Ti uccide un altro giocatore</dt><dd>Quello che porti finisce in un sacco. Resta lì per 3 minuti e lo può aprire chiunque.</dd></div>
              <div><dt>Quello che non perdi mai</dt><dd>Il Gold e tutto ciò che hai lasciato nel Deposito in città.</dd></div>
            </dl>
          </div>
        </section>

        <section className="zone rocks" aria-labelledby="t-rocks">
          <div className="wrap">
            <div className="text">
              <h2 id="t-rocks">L'arma che impugni decide cosa sai fare</h2>
              <p>Non ci sono classi: cambi arma e cambiano le abilità tra cui scegliere. Le armi sono più di quaranta: eccone sei.</p>
            </div>
            <Armoury />
            <div className="runes">
              <div className="text">
                <h3>Sei armi runiche, una runa a scelta</h3>
                <p>La stessa abilità cambia con la runa che ci monti. Prendi il Cerchio:</p>
              </div>
              <ul>
                <li><span className="slot"><img src={asset("item-FireRune.png")} alt="" /></span><p><strong>Fuoco</strong> brucia chi ci sta dentro.</p></li>
                <li><span className="slot"><img src={asset("item-StoneRune.png")} alt="" /></span><p><strong>Pietra</strong> tira tutti al centro e li rallenta.</p></li>
                <li><span className="slot"><img src={asset("item-HolyRune.png")} alt="" /></span><p><strong>Sacra</strong> cura chi ci sta dentro.</p></li>
              </ul>
            </div>
          </div>
        </section>

        <section className="zone forest" aria-labelledby="t-forest">
          <div className="wrap">
            <div className="text">
              <h2 id="t-forest">Dodici portali, mai nello stesso posto</h2>
              <p>Si aprono in giro per la mappa e portano a tre dungeon. Quando ne trovi uno, entra: la prossima volta sarà altrove.</p>
            </div>
            <article className="dungeon">
              <Sprite name="portalDead" ms={110} />
              <div className="text">
                <h3>Dentro il drago morto</h3>
                <p>Tre piani dentro la carcassa di un drago. In fondo batte ancora il Cuore: a ogni battito parte un'onda di fuoco, e ci si salva solo dietro una costola.</p>
              </div>
              <Sprite name="heart" ms={170} boss label="Il Cuore" />
            </article>
            <article className="dungeon">
              <Sprite name="portalMasks" ms={110} />
              <div className="text">
                <h3>La Corte delle Maschere</h3>
                <p>Tre piani di nemici che sembrano giocatori. L'ultimo è il Senza Volto, che ti ruba la faccia, l'arma e le abilità, e te le usa contro.</p>
              </div>
              <Sprite name="faceless" ms={160} boss label="Il Senza Volto" />
            </article>
            <article className="dungeon">
              <Sprite name="portalLight" ms={110} />
              <div className="text">
                <h3>Il Faro Spento</h3>
                <p>Cinque piani al buio: vedi solo quello che illuminano i bracieri. La Falena vola verso la luce, quindi pensa bene a quale accendere.</p>
              </div>
              <Sprite name="moth" ms={130} boss label="La Falena" />
            </article>
          </div>
        </section>

        <section className="zone meadow" aria-labelledby="t-meadow">
          <div className="wrap split">
            <div className="text">
              <h2 id="t-meadow">Si comincia raccogliendo legna</h2>
              <p>Quasi tutto quello che si indossa si può creare. Raccogli i materiali, portali agli artigiani in città, tieni il risultato o vendilo al mercato.</p>
              <p>Più ti avvicini al drago, migliori sono i materiali.</p>
            </div>
            <table>
              <caption className="hidden">Il livello dei materiali in ogni zona</caption>
              <thead><tr><th scope="col">Zona</th><th scope="col">Livello dei materiali</th></tr></thead>
              <tbody>
                <tr className="on-meadow"><th scope="row">Prati di Brina</th><td>1</td></tr>
                <tr className="on-forest"><th scope="row">Bosco Antico</th><td>2</td></tr>
                <tr className="on-rocks"><th scope="row">Alture Spezzate</th><td>2</td></tr>
                <tr className="on-ash"><th scope="row">Terra Bruciata</th><td>3</td></tr>
              </tbody>
            </table>
          </div>
          <div className="wrap">
            <div className="text">
              <h3>Tre modi per arrivare prima</h3>
            </div>
            <ul className="mounts">
              <li><Sprite name="horse" ms={150} />Cavallo</li>
              <li><Sprite name="wolf" ms={150} />Lupo di brina</li>
              <li><Sprite name="cub" ms={150} />Cucciolo di Vharok</li>
            </ul>
            <div className="pair">
              <div className="text">
                <h3>In gruppo</h3>
                <p>Fino a cinque persone. Vedi la vita di tutti, e per curare un compagno basta puntare il suo nome.</p>
              </div>
              <div className="text">
                <h3>Nell'Arena</h3>
                <p>Un'isola nel cielo, fino a 10 contro 10, al massimo per dieci minuti. Qui chi perde non perde niente di quello che porta.</p>
              </div>
            </div>
          </div>
        </section>

        <section className="zone city" aria-labelledby="t-city">
          <div className="houses" aria-hidden="true">
            <img src={asset("house.png")} alt="" /><img src={asset("shop.png")} alt="" /><Sprite name="bruna" ms={170} /><img src={asset("forge.png")} alt="" /><Sprite name="tullio" ms={170} />
          </div>
          <div className="wrap">
            <div className="window download" id="scarica">
              <h2 id="t-city">Il viaggio comincia in città</h2>
              <p>Parti da qui, dalla città: dentro le mura nessuno può farti del male. Ci sono due mercati, gli artigiani e un Deposito da 48 posti.</p>
              <h3>Scarica il gioco</h3>
              <div className="buttons">
                <a className="button" href={`${DOWNLOADS}/drago-windows.zip`}>Windows</a>
                <a className="button" href={`${DOWNLOADS}/drago-mac.zip`}>Mac</a>
                <a className="button" href={`${DOWNLOADS}/drago-linux.zip`}>Linux</a>
              </div>
              <p>Sono circa 40 MB. Il Mac deve avere un chip Apple Silicon, Linux deve essere recente almeno quanto Ubuntu 24.04.</p>
              <div className="pair">
                <div>
                  <h3>La prima volta su Windows</h3>
                  <p>Se compare un avviso, premi «Ulteriori informazioni» e poi «Esegui comunque».</p>
                </div>
                <div>
                  <h3>La prima volta su Mac</h3>
                  <p>Prova ad aprirlo, poi vai in Impostazioni di Sistema, «Privacy e sicurezza», e premi «Apri comunque».</p>
                </div>
              </div>
              <h3>Per giocare</h3>
              <p>Scegli «Online» e crea il tuo personaggio. Con «Play» invece provi il gioco per conto tuo, senza salvare.</p>
              <dl className="keys">
                <div><dt>Tasto destro</dt><dd>cammini e attacchi</dd></div>
                <div><dt><kbd>Q</kbd> <kbd>W</kbd> <kbd>E</kbd></dt><dd>abilità dell'arma</dd></div>
                <div><dt><kbd>R</kbd> <kbd>D</kbd> <kbd>F</kbd></dt><dd>elmo, armatura e scarpe</dd></div>
                <div><dt><kbd>A</kbd></dt><dd>sali sulla cavalcatura</dd></div>
                <div><dt><kbd>I</kbd></dt><dd>inventario</dd></div>
                <div><dt><kbd>N</kbd></dt><dd>mappa</dd></div>
                <div><dt><kbd>Invio</kbd></dt><dd>chat</dd></div>
              </dl>
            </div>
          </div>
        </section>

      </main>
    </>
  );
}
