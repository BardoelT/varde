// Jumping to a record (CSD-039 REQ-11, REQ-12): open its page and view, clear what hides it, scroll to
// it and mark it for a moment. Every page marks the rows it draws with `data-reveal="<kind>:<id>"`
// (`revealKey`) and, where a filter or paging can hide a row, says how to bring it back (`onReveal`).
// This file knows the page and the view of each kind and nothing of the tables.
import { $ } from './dom.js';
import { openView } from './views.js';

/** How long a revealed row stays marked (CSD-039 REQ-12). */
export const HIGHLIGHT_MS = 2000;

/** The page (the `data-section` of its navigation item) and the view of each kind of record (CSD-039 REQ-4). */
const PLACES = {
  person: ['household', null],
  job: ['income', null],
  paycheck: ['income', 'paychecks'],
  investment_account: ['investments', null],
  investment_statement: ['investments', 'statements'],
  bank_account: ['bank', null],
  bank_entry: ['bank', 'entries'],
  house: ['houses', null],
  house_valuation: ['houses', 'valuations'],
  debt: ['debts', null],
  debt_statement: ['debts', 'statements'],
  expense: ['expenses', 'expenses'],
  transaction_account: ['transactions', null],
  category: ['transactions', 'categories'],
  rule: ['transactions', 'categories'],
  transaction: ['transactions', 'transactions'],
  budget: ['transactions', 'categories'],
};

/** What a page does to bring a hidden record back, by kind: clear a filter, show more rows. */
const preparers = new Map();

/** The text a page puts in `data-reveal` for a record. */
export const revealKey = (kind, id) => `${kind}:${id}`;

/**
 * Says how a page brings the record `id` of `kind` back when a filter or paging hides it. It runs after the page
 * and the view are open and may be async; it must leave the row in the page (or leave it out if there is none).
 */
export function onReveal(kind, prepare) {
  preparers.set(kind, prepare);
}

/** The element a page marked for `key`, if it is drawn now. */
function find(key) {
  return [...document.querySelectorAll('[data-reveal]')].find((element) => element.dataset.reveal === key) ?? null;
}

let highlighted = null;
let highlightTimer = null;

/** Marks `element` for `HIGHLIGHT_MS`; a second mark takes the first one away. */
function highlight(element) {
  highlighted?.classList.remove('reveal-highlight');
  clearTimeout(highlightTimer);
  element.classList.add('reveal-highlight');
  highlighted = element;
  highlightTimer = setTimeout(() => {
    element.classList.remove('reveal-highlight');
    highlighted = null;
  }, HIGHLIGHT_MS);
}

/** Opens a page of the left pane, with its header expanded as for any page change (CSD-024 REQ-12). */
export function openPage(section) {
  document.querySelector(`.nav-item[data-section="${section}"]`)?.click();
}

/**
 * Reveals one record. Resolves to `true` when its row is shown and marked, `false` when the page does not have it
 * (CSD-039 REQ-17), after the page and view were opened anyway.
 */
export async function reveal(kind, id) {
  const place = PLACES[kind];
  if (!place) return false;
  const [section, view] = place; // a record of the landing page has no view
  openPage(section);
  openView(section, view ?? 'landing');
  const key = revealKey(kind, id);
  // A filter or paging is only touched when it hides the row (CSD-039 REQ-16).
  let element = find(key);
  if (!element || element.matches('.active-only > .inactive')) {
    await preparers.get(kind)?.(id);
    element = find(key);
  }
  // A budget is drawn for the month or year shown; when it is not in it, the block itself is marked.
  if (!element && kind === 'budget') element = $(`${section}-${view}`);
  if (!element) return false;
  element.scrollIntoView?.({ block: 'center' });
  highlight(element);
  return true;
}
