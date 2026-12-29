import { getJson } from "../data/api";
import { useResource } from "../data/resource";
import type { MarketHistory } from "../data/types";
import { number } from "../logic/format";
import { points, RANGES } from "../logic/history";
import { DataTable } from "../ui/DataTable";
import { Stale, Waiting } from "../ui/States";
import { useQuery } from "../ui/useQuery";
import { PriceChart, when } from "./PriceChart";

export const useHistory = (path: string) =>
  useResource(`history/${path}`, (signal) => getJson<MarketHistory>(`/api/v1/market/${path}/history`, signal), 60_000);

export function PriceHistory({ path }: { path: string }) {
  const history = useHistory(path);
  const [params, set] = useQuery();
  const range = RANGES.find((one) => one.key === params.get("periodo")) ?? RANGES[1];

  return (
    <section>
      <h2>Prezzo e vendite {import.meta.env.MODE === "demo" && <span className="invented">Dati inventati</span>}</h2>
      {!history.data ? (
        <Waiting resource={history} />
      ) : history.data.days.length === 0 ? (
        <p>Qui non l'ha ancora venduto nessuno.</p>
      ) : (
        <>
          <Stale resource={history} />
          <Chart days={history.data.days} range={range} now={history.at!.getTime()} choose={(key) => set({ periodo: key, npagina: "" })} />
        </>
      )}
    </section>
  );
}

function Chart(props: { days: MarketHistory["days"]; range: (typeof RANGES)[number]; now: number; choose: (key: string) => void }) {
  const { days, range, now, choose } = props;
  const spans = points(days, range, now);
  const sold = spans.filter((one) => one.price !== null);
  return (
    <>
      <div className="views" role="group" aria-label="Quanto indietro">
        {RANGES.map((one) => (
          <button key={one.key} type="button" aria-pressed={one.key === range.key} onClick={() => choose(one.key)}>{one.name}</button>
        ))}
      </div>
      {spans.every((one) => one.level === null) ? (
        <p>Nessuna vendita in questo periodo.</p>
      ) : (
        <>
          <ul className="legend">
            <li><i className="key price" />Prezzo</li>
            <li><i className="key quantity" />Pezzi venduti</li>
            {sold.length < spans.length && <li><i className="key held" />Nessuna vendita</li>}
          </ul>
          <PriceChart key={range.key} points={spans} range={range} />
          <details className="more">
            <summary>Mostra i numeri</summary>
            <DataTable
              label="Prezzo e vendite"
              prefix="n"
              rows={sold}
              rowKey={(one) => one.at}
              sort={{ key: "quando", down: true }}
              columns={[
                { key: "quando", name: "Quando", value: (one) => one.at, cell: (one) => when(one.at, range) },
                { key: "prezzo", name: "Prezzo", value: (one) => one.price, cell: (one) => number(Math.round(one.price!)) },
                { key: "pezzi", name: "Venduti", value: (one) => one.quantity, cell: (one) => number(one.quantity) },
              ]}
            />
          </details>
        </>
      )}
    </>
  );
}
