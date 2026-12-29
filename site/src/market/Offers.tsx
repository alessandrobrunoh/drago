import type { Item, Offer, Wiki } from "../data/types";
import { applyFilters, byName, choice, named, readChosen, type Filter } from "../logic/filters";
import { number, percent } from "../logic/format";
import { nameOf } from "../logic/texts";
import { FilterBar } from "../ui/FilterBar";
import { SortHeader } from "../ui/SortHeader";
import { useQuery } from "../ui/useQuery";

interface Column {
  key: string;
  name: string;
  value: (offer: Offer) => number;
  cell: (offer: Offer) => React.ReactNode;
}

/** The offers, to be narrowed and put in order. */
export function Offers({ wiki, item, offers }: { wiki: Wiki; item: Item; offers: Offer[] }) {
  const [params, set] = useQuery();
  // Only what is worn has a rarity and wears out, only runic weapons a rune.
  const isGear = item.slot !== null && item.tier !== null;
  const rank = (rarity: string) => wiki.rarities.findIndex((one) => one.key === rarity);

  const columns: Column[] = [
    { key: "prezzo", name: "Prezzo", value: (offer) => offer.price, cell: (offer) => number(offer.price) },
    { key: "pezzi", name: "Quantità", value: (offer) => offer.quantity, cell: (offer) => number(offer.quantity) },
  ];
  const limit = (key: string, label: string, test: (offer: Offer, limit: number) => boolean): Filter<Offer> => ({
    key, label, kind: "number", main: true, test: (offer, value) => test(offer, Number(value)),
  });
  const filters: Filter<Offer>[] = [limit("massimo", "Prezzo massimo", (offer, most) => offer.price <= most)];
  if (isGear) {
    columns.push({
      key: "rarita",
      name: "Rarità",
      value: (offer) => rank(offer.rarity),
      cell: (offer) => <span className={`rarity-${offer.rarity}`}>{nameOf(wiki.rarities, offer.rarity)}</span>,
    });
    filters.push(...choice("rarita", "Rarità", offers, (offer) => [offer.rarity], named(wiki.rarities), true));
    if (!item.bound) {
      columns.push({ key: "durata", name: "Durabilità", value: (offer) => offer.durability, cell: (offer) => percent(offer.durability) });
      filters.push(limit("durata", "Durabilità da %", (offer, least) => offer.durability >= least));
    }
  }
  if (item.runic) {
    columns.push({
      key: "runa",
      name: "Runa",
      value: (offer) => wiki.runes.findIndex((one) => one.key === offer.rune),
      cell: (offer) => (offer.rune ? `${nameOf(wiki.runes, offer.rune)}${offer.rune_broken ? ", rotta" : ""}` : "nessuna"),
    });
    filters.push(...choice("runa", "Runa", offers, (offer) => (offer.rune ? [offer.rune] : []), byName(named(wiki.runes)), true));
    filters.push({ key: "integra", label: "Senza rune rotte", kind: "check", main: true, test: (offer) => !offer.rune_broken });
  }

  const chosen = readChosen(params, filters);
  const found = applyFilters(offers, filters, chosen);
  const sort = columns.find((column) => column.key === params.get("offerte")) ?? columns[0]!;
  const down = params.get("offverso") === "giu";
  const sorted = [...found].sort((a, b) => (down ? -1 : 1) * (sort.value(a) - sort.value(b)) || a.price - b.price);
  const onSort = (key: string, next: boolean) => set({ offerte: key, offverso: next ? "giu" : "" });

  if (offers.length === 0) return <p>Nessuno lo vende adesso.</p>;
  return (
    <>
      <FilterBar filters={filters} chosen={chosen} rows={offers} count={found.length} noun={["offerta", "offerte"]} onChange={set} />
      <div className="sort-select">
        <label>
          Ordina per
          <select value={sort.key} onChange={(event) => onSort(event.target.value, down)}>
            {columns.map((column) => <option key={column.key} value={column.key}>{column.name}</option>)}
          </select>
        </label>
        <button type="button" className="link" onClick={() => onSort(sort.key, !down)}>{down ? "▼ dal più alto" : "▲ dal più basso"}</button>
      </div>
      {found.length > 0 && (
        <table className="data market">
          <caption className="hidden">Offerte di vendita</caption>
          <thead>
            <tr>
              {columns.map((column) => (
                <SortHeader key={column.key} name={column.name} active={column === sort} down={down} onSort={(next) => onSort(column.key, next)} />
              ))}
            </tr>
          </thead>
          <tbody>
            {sorted.map((offer, index) => (
              <tr key={index}>
                {columns.map((column) => <td key={column.key} data-label={column.name}>{column.cell(offer)}</td>)}
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </>
  );
}
