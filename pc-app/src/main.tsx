import ReactDOM from "react-dom/client";
import "@fontsource-variable/inter";
import "./styles.css";
import PcApp from "./PcApp";
import { Companion } from "./services/Companion";

// The language comes first, so the window never shows up in the wrong one;
// the companion port too, before the first picture URL is built.
const languageLoading = Companion.loadLanguageSetting().catch(() => "" as const);
const portLoading = Companion.loadPort().catch(() => undefined);

void Promise.all([languageLoading, portLoading])
  .then(([language]) => ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(<PcApp language={language} />));
