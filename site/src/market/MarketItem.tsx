import { Link, useParams } from "react-router";
import { getJson } from "../data/api";
import { useOverviews } from "../data/markets";
import { useResource } from "../data/resource";
import type { Item, Market, MarketDetail, Wiki } from "../data/types";
import { itemKind } from "../logic/texts";
import { Icon } from "../ui/Icon";
import { Page, Stale, Unknown, useTitle, Waiting } from "../ui/States";
import { Card } from "../wiki/parts";
import { ItemHead } from "./ItemHead";
import { ItemTabs } from "./ItemTabs";
import { PriceHistory } from "./PriceHistory";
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
  if (resource.error?.status === 404) {
    return <Unknown what="Il mercato non conosce questo oggetto" back="/mercato" label="Vai al mercato" />;
  }
  if (!resource.data) return <Waiting resource={resource} />;
  if (!overviews.data) return <Waiting resource={overviews} />;

  return (
    <>
      <Stale resource={resource} />
      {!item.tradable && <p>Questo oggetto non si può vendere.</p>}
      <ItemHead wiki={wiki} item={item} market={market} overviews={overviews.data} />
      <PriceHistory path={path} />
      <ItemTabs wiki={wiki} item={item} market={market} detail={resource.data} overview={overviews.data[market.key]!} />
    </>
  );
}
