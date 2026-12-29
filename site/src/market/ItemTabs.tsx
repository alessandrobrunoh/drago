import type { Item, Market, MarketDetail, MarketOverview, Wiki } from "../data/types";
import { moment, number } from "../logic/format";
import { DataTable } from "../ui/DataTable";
import { Tabs, type Tab } from "../ui/Tabs";
import { Offers } from "./Offers";
import { Recipe } from "./Recipe";
import { StockChart } from "./StockChart";

interface Props {
  wiki: Wiki;
  item: Item;
  market: Market;
  detail: MarketDetail;
  overview: MarketOverview;
}

/** What one can do with the item, one thing at a time. */
export function ItemTabs({ wiki, item, market, detail, overview }: Props) {
  const { sell, buy, trades } = detail;
  const tabs: Tab[] = [
    {
      key: "compra",
      name: "Compra",
      body: () => (
        <>
          <StockChart sell={sell} buy={buy} />
          {sell.length > 0 && <Offers wiki={wiki} item={item} offers={sell} />}
        </>
      ),
    },
    {
      key: "vendi",
      name: "Vendi",
      body: () =>
        buy.length === 0 ? <p>Adesso nessuno lo cerca.</p> : (
          <>
            <p>Chi lo vuole comprare, e a quanto.</p>
            <DataTable
              label="Richieste di acquisto"
              prefix="r"
              rows={buy}
              rowKey={(_, index) => index}
              sort={{ key: "prezzo", down: true }}
              columns={[
                { key: "prezzo", name: "Prezzo", value: (want) => want.price, cell: (want) => number(want.price) },
                { key: "pezzi", name: "Pezzi", value: (want) => want.quantity, cell: (want) => number(want.quantity) },
              ]}
            />
          </>
        ),
    },
    ...(item.recipe.length > 0
      ? [{ key: "crealo", name: "Crealo", body: () => <Recipe wiki={wiki} item={item} market={market} overview={overview} /> }]
      : []),
    {
      key: "vendite",
      name: "Ultime vendite",
      body: () =>
        trades.length === 0 ? <p>Non è ancora stato venduto.</p> : (
          <DataTable
            label="Ultime vendite"
            prefix="s"
            rows={trades}
            rowKey={(_, index) => index}
            sort={{ key: "quando", down: true }}
            columns={[
              { key: "quando", name: "Quando", value: (one) => one.at, cell: (one) => <time dateTime={one.at}>{moment(one.at)}</time> },
              { key: "prezzo", name: "Prezzo", value: (one) => one.price, cell: (one) => number(one.price) },
              { key: "pezzi", name: "Pezzi", value: (one) => one.quantity, cell: (one) => number(one.quantity) },
            ]}
          />
        ),
    },
  ];
  return <Tabs tabs={tabs} label="Cosa vuoi fare" param="scheda" />;
}
