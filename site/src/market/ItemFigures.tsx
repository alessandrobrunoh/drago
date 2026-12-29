import type { MarketHistory, MarketSummary } from "../data/types";
import { number, rounded } from "../logic/format";
import { DAY, statsSince } from "../logic/series";
import { Tile } from "../ui/Tile";
import { Change } from "./Change";

/** The figures of an item in a market. */
export function ItemFigures({ summary, history }: { summary: MarketSummary | undefined; history: MarketHistory | undefined }) {
  const month = history && statsSince(history.days, (Math.floor(Date.now() / DAY) - 29) * DAY);
  const { sell, buy, last, week, day } = summary ?? {};
  return (
    <dl className="tiles">
      <Tile label="Ultimo prezzo" value={last ? number(last.price) : "—"} note={!last ? "mai venduto" : summary!.change === null ? "nessun confronto in 24 ore" : <><Change value={summary!.change} /> in 24 ore</>} />
      <Tile label="Media pesata, 7 giorni" value={week ? rounded(week.average) : "—"} note="Gold" />
      <Tile label="Minimo e massimo, 30 giorni" value={month ? `${number(month.low)} – ${number(month.high)}` : "—"} note="Gold" />
      <Tile label="Venduti in 24 ore" value={number(day?.quantity ?? 0)} note="pezzi" />
      <Tile
        label="Spread"
        value={sell && buy ? number(sell.price - buy.price) : "—"}
        note={sell && buy ? `${rounded(((sell.price - buy.price) / sell.price) * 100)}% tra chi vende e chi compra` : "manca un lato"}
      />
    </dl>
  );
}
