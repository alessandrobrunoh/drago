import { getJson } from "../data/api";
import { useResource } from "../data/resource";
import type { Bucket, MarketHistory } from "../data/types";
import { number, rounded } from "../logic/format";
import { DAY, HOUR, RANGES, statsSince, type Range } from "../logic/series";
import { Stale, Waiting } from "../ui/States";
import { useQuery } from "../ui/useQuery";
import { Charts, when } from "./Charts";

export const useHistory = (path: string) =>
  useResource(`history/${path}`, (signal) => getJson<MarketHistory>(`/api/v1/market/${path}/history`, signal), 60_000);

/** The sales over time, with the choice of how long and how drawn. */
export function History({ history }: { history: ReturnType<typeof useHistory> }) {
  const [params, set] = useQuery();
  const range = RANGES.find((one) => one.key === params.get("periodo")) ?? RANGES[1];
  const candles = params.get("grafico") === "candele";
  const average = params.get("media") === "si";
  if (!history.data) return <Waiting resource={history} />;
  const now = history.at!.getTime();
  const buckets = history.data[range.source];
  const unit = range.source === "hours" ? HOUR : DAY;
  const since = (Math.floor(now / unit) - range.count + 1) * unit;
  const shown = buckets.filter((one) => Date.parse(one.at) >= since);
  const ever = history.data.days.length > 0 || history.data.hours.length > 0;

  return (
    <section>
      <h2>Andamento {import.meta.env.MODE === "demo" && <span className="invented">Dati inventati</span>}</h2>
      <Stale resource={history} />
      {!ever ? (
        <p>Qui non è stato venduto nell'ultimo anno: non c'è un grafico da mostrare.</p>
      ) : (
        <>
          <div className="controls">
            <div className="views" role="group" aria-label="Periodo">
              {RANGES.map((one) => (
                <button key={one.key} type="button" aria-pressed={one.key === range.key} onClick={() => set({ periodo: one.key })}>{one.name}</button>
              ))}
            </div>
            <div className="views" role="group" aria-label="Tipo di grafico">
              <button type="button" aria-pressed={!candles} onClick={() => set({ grafico: "" })}>Linea</button>
              <button type="button" aria-pressed={candles} onClick={() => set({ grafico: "candele" })}>Candele</button>
            </div>
            <label className="check">
              <input type="checkbox" checked={average} onChange={(event) => set({ media: event.target.checked ? "si" : "" })} />
              Media mobile
            </label>
          </div>
          <ul className="legend">
            {candles ? (
              <>
                <li><i className="key rise" />Salita (vuota): chiude sopra l'apertura</li>
                <li><i className="key fall" />Discesa (piena): chiude sotto</li>
              </>
            ) : (
              <>
                <li><i className="key price" />Media dei prezzi, con la fascia dal minimo al massimo</li>
                <li><i className="key gap" />Nessuna vendita in mezzo</li>
              </>
            )}
            {average && <li><i className="key trend" />Media mobile</li>}
          </ul>
          {shown.length === 0 ? (
            <p>Nessuna vendita in questo periodo: prova un periodo più lungo.</p>
          ) : (
            <>
              <p className="hidden">{summary(shown, range)}</p>
              {shown.length === 1 && shown[0]!.trades === 1 && <p>In questo periodo c'è una sola vendita.</p>}
              <Charts key={`${history.data.market}/${history.data.item}/${range.key}`} buckets={buckets} range={range} candles={candles} average={average} now={now} />
              <Data buckets={shown} range={range} />
            </>
          )}
        </>
      )}
    </section>
  );
}

/** The chart in one sentence, for who cannot see it. */
function summary(buckets: Bucket[], range: Range) {
  const { average, low, high } = statsSince(buckets, 0)!;
  const quantity = buckets.reduce((sum, one) => sum + one.quantity, 0);
  return `Negli ultimi ${range.name}: ${number(quantity)} pezzi venduti, media ${rounded(average)} Gold, minimo ${number(low)}, massimo ${number(high)}, ultimo ${number(buckets.at(-1)!.close)}.`;
}

function Data({ buckets, range }: { buckets: Bucket[]; range: Range }) {
  return (
    <details className="more">
      <summary>Mostra i dati</summary>
      <div className="scroll" tabIndex={0} role="region" aria-label="Dati del grafico">
        <table className="data small">
          <caption className="hidden">Vendite, {range.name}</caption>
          <thead>
            <tr>
              <th scope="col">{range.source === "hours" ? "Ora" : "Giorno"}</th>
              <th scope="col">Media</th>
              <th scope="col">Min</th>
              <th scope="col">Max</th>
              <th scope="col">Pezzi</th>
            </tr>
          </thead>
          <tbody>
            {[...buckets].reverse().map((one) => (
              <tr key={one.at}>
                <th scope="row">{when(Date.parse(one.at), range, 1)}</th>
                <td>{rounded(one.average)}</td>
                <td>{number(one.low)}</td>
                <td>{number(one.high)}</td>
                <td>{number(one.quantity)}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </details>
  );
}
