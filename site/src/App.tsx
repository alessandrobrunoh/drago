import { useEffect } from "react";
import { NavLink, Route, Routes, useLocation } from "react-router";
import { AccountPage } from "./account/AccountPage";
import { LoginPage, RegisterPage } from "./account/Entrance";
import { useSession } from "./account/session";
import { ApiPage } from "./docs/ApiPage";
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
          <NavLink to="/" end aria-label="Drago di Cenere">Drago<span className="rest"> di Cenere</span></NavLink>
          <NavLink to="/wiki">Wiki</NavLink>
          <NavLink to="/mercato">Mercato</NavLink>
          {/* Not under "/api": those addresses are of the server. */}
          <NavLink to="/documentazione-api">API</NavLink>
          <SessionLink />
        </nav>
      </header>
      {import.meta.env.MODE === "demo" && (
        <p className="demo">Versione dimostrativa: la wiki è vera, il mercato e il personaggio sono inventati.</p>
      )}
      <Routes>
        <Route path="/" element={<Home />} />
        <Route path="/wiki" element={<WikiList />} />
        <Route path="/wiki/:tipo/:chiave" element={<WikiEntry />} />
        <Route path="/mercato" element={<MarketList />} />
        <Route path="/mercato/:oggetto" element={<MarketItem />} />
        <Route path="/documentazione-api" element={<ApiPage />} />
        <Route path="/accedi" element={<LoginPage />} />
        <Route path="/registrati" element={<RegisterPage />} />
        <Route path="/account" element={<AccountPage />} />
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

/**
 * "Accedi" until the server names somebody. Its width is fixed, so that the name
 * arrives without moving the other links; a question that fails changes nothing.
 */
function SessionLink() {
  const { account } = useSession();
  return (
    <NavLink className="session" to={account ? "/account" : "/accedi"} title={account?.name}>
      <span>{account ? account.name : "Accedi"}</span>
    </NavLink>
  );
}
