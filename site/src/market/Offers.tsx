import type { Item, Offer, Wiki } from "../data/types";
import { applyFilters, byName, choice, named, readChosen, type Filter } from "../logic/filters";
import { number, percent } from "../logic/format";
import { nameOf } from "../logic/texts";
import { DataTable, type Column } from "../ui/DataTable";
import { FilterBar } from "../ui/FilterBar";
import { useQuery } from "../ui/useQuery";

/** The offers, one for each price and quality. */
export function Offers({ wiki, item, offers }: { wiki: Wiki; item: Item; offers: Offer[] }) {
  const [params, set] = useQuery();
  // Only what is worn has a rarity and wears out, only runic weapons a rune.
  const isGear = item.slot !== null && item.tier !== null;
  const rank = (rarity: string) => wiki.rarities.findIndex((one) => one.key === rarity);

  const columns: Column<Offer>[] = [
    { key: "prezzo", name: "Prezzo", value: (offer) => offer.price, cell: (offer) => number(offer.price) },
    { key: "pezzi", name: "Pezzi", value: (offer) => offer.quantity, cell: (offer) => number(offer.quantity) },
  ];
  const filters: Filter<Offer>[] = [
    { key: "massimo", label: "Prezzo massimo", kind: "number", main: true, test: (offer, value) => offer.price <= Number(value) },
  ];
  if (isGear) {
    columns.push({
      key: "rarita",
      name: "Rarità",
      value: (offer) => rank(offer.rarity),
      cell: (offer) => <span className={`rarity-${offer.rarity}`}>{nameOf(wiki.rarities, offer.rarity)}</span>,
    });
    filters.push(...choice("rarita", "Rarità", offers, (offer) => [offer.rarity], named(wiki.rarities), true));
    if (!item.bound) {
      columns.push({ key: "durata", name: "Durata", value: (offer) => offer.durability, cell: (offer) => percent(offer.durability) });
    }
  }
  if (item.runic) {
    columns.push({
      key: "runa",
      name: "Runa",
      value: (offer) => (offer.rune ? nameOf(wiki.runes, offer.rune) : null),
      cell: (offer) => (offer.rune ? `${nameOf(wiki.runes, offer.rune)}${offer.rune_broken ? ", rotta" : ""}` : "nessuna"),
    });
    filters.push(...choice("runa", "Runa", offers, (offer) => (offer.rune ? [offer.rune] : []), byName(wiki.runes.map((rune) => ({ value: rune.key, label: rune.name, icon: { kind: "items" as const, name: rune.item } }))), true));
  }

  if (offers.length === 0) return <p>Adesso nessuno lo vende.</p>;
  // A handful of offers is read at a glance: nothing to filter.
  const narrow = offers.length > 5;
  const chosen = narrow ? readChosen(params, filters) : {};
  const found = applyFilters(offers, filters, chosen);
  return (
    <>
      <h3>Le offerte</h3>
      {narrow && (
        <FilterBar
          filters={filters}
          chosen={chosen}
          rows={offers}
          count={found.length}
          noun={["offerta", "offerte"]}
          onChange={(changes, replace) => set({ ...changes, opagina: "" }, replace)}
        />
      )}
      {found.length > 0 && (
        <DataTable label="Offerte" prefix="o" rows={found} columns={columns} rowKey={(_, index) => index} />
      )}
    </>
  );
}
