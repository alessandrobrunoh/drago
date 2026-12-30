import { useQuery } from "./useQuery";

export interface Tab {
  key: string;
  name: string;
  body: () => React.ReactNode;
}

/** One part of a page at a time, named in the address. The arrows move. */
export function Tabs({ tabs, label, param }: { tabs: Tab[]; label: string; param: string }) {
  const [params, set] = useQuery();
  const chosen = tabs.find((one) => one.key === params.get(param)) ?? tabs[0]!;
  const choose = (key: string) => set({ [param]: key === tabs[0]!.key ? "" : key });

  const keys = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const at = tabs.indexOf(chosen);
    const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: tabs.length - 1 }[event.key];
    if (to === undefined) return;
    event.preventDefault();
    const next = (to + tabs.length) % tabs.length;
    choose(tabs[next]!.key);
    event.currentTarget.querySelectorAll("button")[next]!.focus();
  };

  return (
    <section className="tabbed">
      <div className="tabs" role="tablist" aria-label={label} onKeyDown={keys}>
        {tabs.map((one) => (
          <button
            key={one.key}
            id={`tab-${one.key}`}
            type="button"
            role="tab"
            aria-selected={one === chosen}
            aria-controls="tab-panel"
            tabIndex={one === chosen ? 0 : -1}
            onClick={() => choose(one.key)}
          >
            {one.name}
          </button>
        ))}
      </div>
      <div id="tab-panel" role="tabpanel" aria-labelledby={`tab-${chosen.key}`}>{chosen.body()}</div>
    </section>
  );
}
