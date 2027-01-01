// The button "Active only" of a list of debts or houses (CSD-011 REQ-37, CSD-015 REQ-31). Rust says which rows
// are active; the style sheet hides the others on the landing page while the button is on, so that the view of
// one item keeps its row. The choice lives here only and is never stored.
import { $ } from './dom.js';

const all = new Set();

/**
 * Wires the button `button` to the list `list`, with `note` as the text of a list without an active row.
 * The page draws its rows with the class `inactive` and then calls `render`.
 */
export function initActiveOnly({ button, list, note }) {
  let on = false;
  function render() {
    const rows = [...$(list).children];
    const inactive = rows.filter((row) => row.classList.contains('inactive')).length;
    $(button).hidden = inactive === 0;
    $(button).setAttribute('aria-pressed', String(on));
    $(list).classList.toggle('active-only', on);
    $(note).hidden = !(on && rows.length > 0 && inactive === rows.length);
  }
  const set = (value) => {
    on = value;
    render();
  };
  $(button).addEventListener('click', () => set(!on));
  const toggle = { render, off: () => set(false) };
  all.add(toggle);
  return toggle;
}

/** Switches every "Active only" off, when another project is opened. */
export function resetActiveOnly() {
  for (const toggle of all) toggle.off();
}
