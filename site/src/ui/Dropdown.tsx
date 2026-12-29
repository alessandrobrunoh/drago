import { useEffect, useId, useLayoutEffect, useRef, useState } from "react";
import type { IconKind } from "../logic/catalog";
import { number } from "../logic/format";
import { place, step, typed, type Place } from "../logic/listbox";
import { Icon } from "./Icon";
import { Arrow, Tick } from "./Marks";

export interface Choice {
  value: string;
  label: string;
  icon?: { kind: IconKind; name: string };
}

interface Props {
  label: string;
  value: string;
  options: Choice[];
  onChange: (value: string) => void;
  className?: string;
  /** How many results an option gives; asked only while the list is open. */
  count?: (value: string) => number;
}

/** Below this width the list opens at the bottom of the screen. */
const phone = matchMedia("(max-width: 599px)");

/**
 * The choice of one option among some, drawn as the game draws it. Focus stays
 * on the box; the arrows move the active option of the list.
 */
export function Dropdown({ label, value, options, onChange, className, count }: Props) {
  const id = useId();
  const root = useRef<HTMLDivElement>(null);
  const box = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLUListElement>(null);
  const letters = useRef({ text: "", at: 0 });
  const [active, setActive] = useState<number | null>(null);
  const [where, setWhere] = useState<Place>();
  const open = active !== null;
  const selected = Math.max(0, options.findIndex((one) => one.value === value));
  const chosen = options[selected];

  const show = (at = selected) => setActive(at);
  const close = () => setActive(null);
  const choose = (index: number) => {
    close();
    const next = options[index];
    if (next && next.value !== value) onChange(next.value);
  };

  // The list follows its box while the page moves; a phone keeps the page still.
  useLayoutEffect(() => {
    if (!open) return;
    if (phone.matches) {
      setWhere(undefined);
      const page = document.documentElement;
      page.style.overflow = "hidden";
      return () => {
        page.style.overflow = "";
      };
    }
    const move = () => {
      const page = document.documentElement;
      const head = document.querySelector("header.site")?.getBoundingClientRect().bottom ?? 0;
      const view = { width: page.clientWidth, height: page.clientHeight, head };
      setWhere(place(box.current!.getBoundingClientRect(), view, options.length * 44 + 48));
    };
    move();
    addEventListener("scroll", move, true);
    addEventListener("resize", move);
    return () => {
      removeEventListener("scroll", move, true);
      removeEventListener("resize", move);
    };
  }, [open, options.length]);

  useEffect(() => {
    if (!open) return;
    const outside = (event: PointerEvent) => {
      if (!root.current!.contains(event.target as Node)) close();
    };
    document.addEventListener("pointerdown", outside);
    return () => document.removeEventListener("pointerdown", outside);
  }, [open]);

  // The active option stays in sight, without moving the page.
  useLayoutEffect(() => {
    const scroller = list.current;
    const item = active === null ? undefined : (scroller?.children[active] as HTMLElement | undefined);
    if (!scroller || !item) return;
    if (item.offsetTop < scroller.scrollTop) scroller.scrollTop = item.offsetTop;
    const end = item.offsetTop + item.offsetHeight - scroller.clientHeight;
    if (end > scroller.scrollTop) scroller.scrollTop = end;
  }, [active, where]);

  function keys(event: React.KeyboardEvent) {
    const { key } = event;
    if (event.ctrlKey || event.metaKey) return;
    const typing = key.length === 1 && (key !== " " || (letters.current.text !== "" && event.timeStamp - letters.current.at < 500));
    if (typing) {
      const before = event.timeStamp - letters.current.at < 500 ? letters.current.text : "";
      letters.current = { text: before + key, at: event.timeStamp };
      const found = typed(options.map((one) => one.label), letters.current.text, active ?? selected);
      show(found ?? active ?? selected);
    } else if (!open) {
      if (!["Enter", " ", "ArrowDown", "ArrowUp", "Home", "End"].includes(key)) return;
      show(key === "Home" ? 0 : key === "End" ? options.length - 1 : selected);
    } else if (key === "Tab") {
      // Chooses, and lets the focus move on.
      return choose(active);
    } else if (key === "Enter" || key === " " || (key === "ArrowUp" && event.altKey)) {
      choose(active);
    } else if (key === "Escape") {
      close();
    } else {
      const next = step(key, active, options.length);
      if (next === undefined) return;
      setActive(next);
    }
    event.preventDefault();
    event.stopPropagation();
  }

  return (
    <div ref={root} className={className ? `dropdown ${className}` : "dropdown"}>
      <span id={`${id}label`} className="dropdown-label" onClick={() => box.current!.focus()}>{label}</span>
      <div
        ref={box}
        className="dropdown-box"
        role="combobox"
        tabIndex={0}
        aria-labelledby={`${id}label`}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={`${id}list`}
        aria-activedescendant={open ? `${id}${active}` : undefined}
        onClick={() => (open ? close() : show())}
        onKeyDown={keys}
        onBlur={close}
      >
        {chosen?.icon && <Picture icon={chosen.icon} />}
        <span className="dropdown-value">{chosen?.label}</span>
        <Arrow />
      </div>
      {open && <div className="dropdown-shade" onMouseDown={(event) => event.preventDefault()} onClick={close} />}
      <div
        className="dropdown-panel"
        hidden={!open}
        style={where && { left: where.left, width: where.width, top: where.top, bottom: where.bottom }}
        // The focus stays on the box.
        onMouseDown={(event) => event.preventDefault()}
      >
        <p className="dropdown-title" aria-hidden="true">{label}</p>
        <ul ref={list} id={`${id}list`} role="listbox" aria-labelledby={`${id}label`} style={where && { maxHeight: where.maxHeight - 48 }}>
          {open &&
            options.map((one, index) => (
              <li
                key={one.value}
                id={`${id}${index}`}
                role="option"
                aria-selected={index === selected}
                className={index === active ? "active" : undefined}
                onPointerMove={() => setActive(index)}
                onClick={() => choose(index)}
              >
                <span className="dropdown-tick">{index === selected && <Tick />}</span>
                {one.icon && <Picture icon={one.icon} />}
                <span className="dropdown-value">{one.label}</span>
                {count && <span className="dropdown-count">{number(count(one.value))}</span>}
              </li>
            ))}
        </ul>
      </div>
    </div>
  );
}

function Picture({ icon }: { icon: NonNullable<Choice["icon"]> }) {
  return (
    <span className="dropdown-picture">
      <Icon kind={icon.kind} name={icon.name} scale={icon.kind === "actors" || icon.kind === "npcs" ? 1 : 2} />
    </span>
  );
}
