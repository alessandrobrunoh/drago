import { Link, useParams } from "react-router";
import { getJson } from "../data/api";
import { useOverviews } from "../data/markets";
import { useResource } from "../data/resource";
import type { Item, Market, MarketDetail, Wiki } from "../data/types";
import { entryPath } from "../logic/catalog";
import { moment, number } from "../logic/format";
import { itemKind } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { Card, Section, Table } from "../wiki/parts";
import { Compare } from "./Compare";
import { Crafting } from "./Crafting";
import { Depth } from "./Depth";
import { History, useHistory } from "./History";
import { ItemFigures } from "./ItemFigures";
import { Offers } from "./Offers";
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
        wide
      >
        <p><Link to={entryPath("oggetto", item.key)}>La scheda nella wiki</Link></p>
        <p>Si compra e si vende nel gioco. Prezzi in Gold, per un pezzo.</p>
        {!item.tradable && <p>Questo oggetto non si può vendere.</p>}
        <MarketChoice wiki={wiki} chosen={asked} path={`/mercato/${item.key}`} />
        <Prices key={`${market.key}/${item.key}`} wiki={wiki} market={market} item={item} />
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
  const overviews = useOverviews(wiki);
  const history = useHistory(path);
  if (resource.error?.status === 404) {
    return <Unknown what="Il mercato non conosce questo oggetto" back="/mercato" label="Vai al mercato" />;
  }
  if (!resource.data) return <Waiting resource={resource} />;
  if (!overviews.data) return <Waiting resource={overviews} />;
  const { sell, buy, trades } = resource.data;
  const overview = overviews.data[market.key]!;
  const gear = item.slot !== null;

  return (
    <>
      <Stale resource={resource} />
      <ItemFigures summary={overview.items.find((one) => one.item === item.key)} history={history.data} />
      {gear && <p className="fees">Le medie mettono insieme rarità e rune diverse: le vendite non le registrano.</p>}
      <History history={history} />
      <Section title="Profondità del mercato">
        <Depth sell={sell} buy={buy} />
      </Section>
      <Section title="Nei mercati">
        <Compare wiki={wiki} item={item} market={market} overviews={overviews.data} />
      </Section>
      {item.recipe.length > 0 && (
        <Section title="Quanto costa crearlo">
          <Crafting wiki={wiki} item={item} market={market} overview={overview} />
        </Section>
      )}
      <Section title="In vendita">
        <Offers wiki={wiki} item={item} offers={sell} />
      </Section>
      <Section title="Richieste di acquisto">
        {buy.length === 0 ? <p>Nessuno lo cerca adesso.</p> : (
          <Table label="Richieste di acquisto" head={["Prezzo", "Quantità"]} rows={buy.map((want) => [number(want.price), number(want.quantity)])} />
        )}
      </Section>
      <Section title="Ultime vendite">
        {trades.length === 0 ? <p>Non è ancora stato venduto.</p> : (
          <Table
            label="Ultime vendite"
            head={["Quando", "Prezzo", "Quantità"]}
            rows={trades.map((trade) => [<time dateTime={trade.at}>{moment(trade.at)}</time>, number(trade.price), number(trade.quantity)])}
          />
        )}
      </Section>
    </>
  );
}
