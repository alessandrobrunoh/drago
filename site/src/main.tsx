import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { BrowserRouter } from "react-router";
import { SessionProvider } from "./account/session";
import { App } from "./App";
import "./style/base.css";
import "./style/home.css";
import "./style/data.css";
import "./style/filters.css";
import "./style/market.css";
import "./style/tables.css";
import "./style/dropdown.css";
import "./style/account.css";
import "./style/docs.css";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    {/* The filters are read back from the address at every key: no transitions. */}
    <BrowserRouter useTransitions={false} basename={import.meta.env.BASE_URL}>
      <SessionProvider>
        <App />
      </SessionProvider>
    </BrowserRouter>
  </StrictMode>,
);
