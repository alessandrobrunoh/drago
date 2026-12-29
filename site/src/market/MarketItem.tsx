import { Link, useParams } from "react-router";
import { getJson } from "../data/api";
import { useResource } from "../data/resource";
import type { Item, Market, MarketDetail, Offer, Wiki } from "../data/types";
import { entryPath } from "../logic/catalog";
import { gold, moment, number, percent } from "../logic/format";
import { itemKind, nameOf } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { Card, Section, Table } from "../wiki/parts";
import { MarketChoice, REFRESH, useMarket, WithWiki } from "./shared";

export function MarketItem() {
  const { oggetto = "" } = useParams();
  return (
    <Page zone="city">
      <WithWiki>{(wiki) => <Chosen wiki={wiki} itemKey={oggetto} />}</WithWiki>
    </Page>
  );
}

function Chosen({ wiki, itemKey }: { wiki: Wiki; itemKey: string }) {
  const { asked, market } = useMarket(wiki);
  const item = wiki.items.find((one) => one.key === itemKey);
  useTitle(item ? `${item.full_name} al mercato` : "Mercato");
  if (!item) return <Unknown what="Questo oggetto non esiste" back="/mercato" label="Vai al mercato" />;
  if (!market) return <Unknown what="Questo mercato non esiste" back="/mercato" label="Vai al mercato" />;
  return (
    <>
      <p className="back"><Link to={`/mercato?mercato=${market.key}`}>Tutto il mercato</Link></p>
      <Card
        picture={<span className="slot"><Icon kind="items" name={item.key} /></span>}
        title={item.full_name}
        kind={itemKind(wiki, item)}
      >
        <p><Link to={entryPath("oggetto", item.key)}>La scheda nella wiki</Link></p>
        <p>Si compra e si vende nel gioco.</p>
        {!item.tradable && <p>Questo oggetto non si può vendere.</p>}
        <MarketChoice wiki={wiki} chosen={asked} path={`/mercato/${item.key}`} />
        <Prices wiki={wiki} market={market} item={item} />
      </Card>
    </>
  );
}

function Prices({ wiki, market, item }: { wiki: Wiki; market: Market; item: Item }) {
  const path = `${encodeURIComponent(market.key)}/${encodeURIComponent(item.key)}`;
  const resource = useResource(
    `market/${path}`,
    (signal) => getJson<MarketDetail>(`/api/v1/market/${path}`, signal),
    REFRESH,
  );
  if (resource.error?.status === 404) {
    return <Unknown what="Il mercato non conosce questo oggetto" back="/mercato" label="Vai al mercato" />;
  }
  if (!resource.data) return <Waiting resource={resource} />;
  const { sell, buy, trades } = resource.data;

  // Only what is worn has a rarity and wears out, only runic weapons a rune.
  const isGear = item.slot !== null && item.tier !== null;
  const columns: { name: string; cell: (offer: Offer) => React.ReactNode }[] = [
    { name: "Prezzo", cell: (offer) => gold(offer.price) },
    { name: "Quantità", cell: (offer) => number(offer.quantity) },
  ];
  if (isGear) {
    columns.push({
      name: "Rarità",
      cell: (offer) => <span className={`rarity-${offer.rarity}`}>{nameOf(wiki.rarities, offer.rarity)}</span>,
    });
    if (!item.bound) columns.push({ name: "Durabilità", cell: (offer) => percent(offer.durability) });
  }
  if (item.runic) {
    columns.push({
      name: "Runa",
      cell: (offer) =>
        offer.rune ? `${nameOf(wiki.runes, offer.rune)}${offer.rune_broken ? ", rotta" : ""}` : "nessuna",
    });
  }

  return (
    <>
      <Stale resource={resource} />
      <Section title="In vendita">
        {sell.length === 0 ? <p>Nessuno lo vende adesso.</p> : (
          <Table
            label="Offerte di vendita"
            stack
            head={columns.map((column) => column.name)}
            rows={sell.map((offer) => columns.map((column) => column.cell(offer)))}
          />
        )}
      </Section>
      <Section title="Richieste di acquisto">
        {buy.length === 0 ? <p>Nessuno lo cerca adesso.</p> : (
          <Table label="Richieste di acquisto" head={["Prezzo", "Quantità"]} rows={buy.map((want) => [gold(want.price), number(want.quantity)])} />
        )}
      </Section>
      <Section title="Ultime vendite">
        {trades.length === 0 ? <p>Non è ancora stato venduto.</p> : (
          <Table
            label="Ultime vendite"
            head={["Quando", "Prezzo", "Quantità"]}
            rows={trades.map((trade) => [<time dateTime={trade.at}>{moment(trade.at)}</time>, gold(trade.price), number(trade.quantity)])}
          />
        )}
      </Section>
    </>
  );
}
