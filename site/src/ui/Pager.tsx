import { number } from "../logic/format";
import { pageList, SIZES } from "../logic/paging";
import { Dropdown } from "./Dropdown";

interface Props {
  total: number;
  page: number;
  pages: number;
  from: number;
  to: number;
  size: number;
  onPage: (page: number) => void;
  onSize: (size: number) => void;
}

export function Pager({ total, page, pages, from, to, size, onPage, onSize }: Props) {
  // Everything fits on one page, whatever its size.
  if (total <= SIZES[0]) return null;
  return (
    <nav className="pager" aria-label="Pagine">
      <p>{number(from + 1)}–{number(to)} di {number(total)}</p>
      {pages > 1 && (
        <ul>
          <li>
            <button type="button" disabled={page === 1} onClick={() => onPage(page - 1)} aria-label="Pagina precedente">◀</button>
          </li>
          {pageList(page, pages).map((one, index) => (
            <li key={one ?? `jump${index}`} className={one !== null && Math.abs(one - page) === 1 && one !== 1 && one !== pages ? "near" : undefined}>
              {one === null ? (
                <span aria-hidden="true">…</span>
              ) : (
                <button type="button" aria-current={one === page ? "page" : undefined} aria-label={`Pagina ${one}`} onClick={() => onPage(one)}>
                  {one}
                </button>
              )}
            </li>
          ))}
          <li>
            <button type="button" disabled={page === pages} onClick={() => onPage(page + 1)} aria-label="Pagina successiva">▶</button>
          </li>
        </ul>
      )}
      <Dropdown
        className="inline"
        label="Righe per pagina"
        value={String(size)}
        options={SIZES.map((one) => ({ value: String(one), label: String(one) }))}
        onChange={(value) => onSize(Number(value))}
      />
    </nav>
  );
}
