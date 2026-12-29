/** The head of a column that orders its table: once one way, again the other. */
export function SortHeader(props: { name: string; active: boolean; down: boolean; onSort: (down: boolean) => void }) {
  const { name, active, down, onSort } = props;
  return (
    <th scope="col" aria-sort={active ? (down ? "descending" : "ascending") : undefined}>
      <button type="button" className="sort" onClick={() => onSort(active ? !down : false)}>
        {name}
        <span aria-hidden="true">{active ? (down ? " ▼" : " ▲") : ""}</span>
      </button>
    </th>
  );
}
