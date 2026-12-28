// The views of a page (CSD-042): one landing page instead of tabs. A page is made of blocks, `<page>-<name>`.
// The landing shows some of them, "compact" ones with only their newest rows; `[data-open-view]` opens one
// view in full, and a row of the landing list opens the records of that one item. The view lives in the DOM
// only, so it is kept while the app runs, also when another page is chosen, and never stored. Choosing the
// page that is already shown goes back to its landing page.
import { errorText } from './ipc.js';
import { $, showToast } from './dom.js';
import { resetPageHeader } from './page-header.js';

/** The views of every wired page, by page key (`bank`). */
const pages = new Map();

const run = (action) => Promise.resolve(action?.()).catch((error) => showToast(errorText(error)));

/** Back to the landing page of `key`, or of every page without a key, without asking Rust anything. */
export function resetViews(key) {
  if (key === undefined) pages.forEach((page) => page.show('landing'));
  else pages.get(key)?.show('landing');
}

/** Opens the view `name` of a page; `landing` (the default) is its landing page. */
export function openView(key, name = 'landing') {
  pages.get(key)?.open(name);
}

/**
 * Wires the views of the page `key`.
 * - `landing`: the blocks of the landing page; `compact`: those of them that show only their newest rows.
 * - `views`: `{ name: [blocks] }`, each opened by a `[data-open-view="<name>"]` button of the page.
 * - `item`: `{ list, records, filter }`: a row of the list `list` opens the view "item", which shows that row
 *   and the view `records` filtered to it.
 * - `filter`: the filter of the records, cleared on the way back to the landing page.
 * - `onOpen`: `{ name: action }`, run when a view (also `landing`) is opened.
 * - `onLeave`: run on the way back to the landing page from another view; true when it narrowed the records.
 */
export function initViews(key, { landing, compact = [], views = {}, item = null, filter = item?.filter, onOpen = {}, onLeave }) {
  const section = $(key);
  const blocks = [...new Set([...landing, ...Object.values(views).flat()])];
  let itemId = null;

  /** Hides every row of the list but the open one; false when that row is gone. */
  function markItem() {
    const rows = [...$(item.list).children];
    for (const row of rows) row.hidden = itemId !== null && row.dataset.item !== itemId;
    return itemId === null || rows.some((row) => row.dataset.item === itemId);
  }

  /** Shows a view. It never asks Rust anything. */
  function show(name, id = null) {
    itemId = id;
    const visible = name === 'landing' ? landing : name === 'item' ? [landing[0], ...views[item.records]] : views[name];
    for (const block of blocks) {
      const element = $(`${key}-${block}`);
      element.hidden = !visible.includes(block);
      element.classList.toggle('compact', name === 'landing' && compact.includes(block));
    }
    section.dataset.view = name;
    $(`${key}-back`).hidden = name === 'landing';
    if (item) markItem();
  }

  /** Clears what the view left behind: a narrowed list would show up on the landing page. */
  function leave(from) {
    if (from === 'landing') return;
    const filtered = from === 'item' || filter?.payload();
    const narrowed = onLeave?.();
    if (filtered || narrowed) run(() => filter.reset());
  }

  function open(name, id = null) {
    const from = section.dataset.view;
    show(name, id);
    if (name === 'landing') leave(from);
    resetPageHeader();
    run(onOpen[name]);
  }

  async function openItem(id) {
    show('item', id);
    resetPageHeader();
    $(`${key}-back`).focus();
    await item.filter.showOnly(id);
  }

  section.addEventListener('click', (event) => {
    const button = event.target.closest('[data-open-view]');
    if (button) {
      open(button.dataset.openView);
      $(`${key}-back`).focus();
      return;
    }
    const link = event.target.closest('[data-open-item]');
    if (link) run(() => openItem(link.dataset.openItem));
  });
  $(`${key}-back`).addEventListener('click', () => open('landing'));
  // Choosing the page again in the left pane goes back to its landing page; coming from another page keeps the
  // view. Capture, so this runs before the navigation makes the page the active one.
  document.querySelector(`.nav-item[data-section="${key}"]`).addEventListener(
    'click',
    () => {
      if (section.classList.contains('active')) open('landing');
      else run(onOpen[section.dataset.view]);
    },
    true,
  );
  if (item) {
    // A reload draws the list again; a deleted item leads back to the landing page.
    new window.MutationObserver(() => {
      if (itemId !== null && !markItem()) open('landing');
    }).observe($(item.list), { childList: true });
  }
  pages.set(key, {
    show: (name) => show(name),
    open,
    /** The item whose records are open, or `null`. */
    get item() {
      return itemId;
    },
  });
  show('landing');
}

/** The id of the item open on the page `key`, or `null`: the Add dialogs start on it. */
export const openItemId = (key) => pages.get(key)?.item ?? null;
