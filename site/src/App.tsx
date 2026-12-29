import { useEffect } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router";
import { Home } from "./home/Home";
import { MarketItem } from "./market/MarketItem";
import { MarketList } from "./market/MarketList";
import { Page, Unknown } from "./ui/States";
import { WikiEntry } from "./wiki/WikiEntry";
import { WikiList } from "./wiki/WikiList";

export function App() {
  const { pathname } = useLocation();
  useEffect(() => {
    window.scrollTo({ top: 0, behavior: "instant" });
  }, [pathname]);

  return (
    <>
      <a className="skip" href="#contenuto">Salta al contenuto</a>
      <header className="site">
        <nav aria-label="Pagine">
          <NavLink to="/" end>Drago di Cenere</NavLink>
          <NavLink to="/wiki">Wiki</NavLink>
          <NavLink to="/mercato">Mercato</NavLink>
        </nav>
      </header>
      <Routes>
        <Route path="/" element={<Home />} />
        <Route path="/wiki" element={<WikiList />} />
        <Route path="/wiki/:tipo/:chiave" element={<WikiEntry />} />
        <Route path="/mercato" element={<MarketList />} />
        <Route path="/mercato/:oggetto" element={<MarketItem />} />
        <Route
          path="*"
          element={
            <Page zone="ash">
              <Unknown what="Questa pagina non esiste" back="/" label="Torna all'inizio" />
            </Page>
          }
        />
      </Routes>
    </>
  );
}
