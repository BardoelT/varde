// Quick search (CSD-039): a palette that finds the pages and every record of the open project and jumps to it.
// Rust matches the records (`search`); the pages are not project data, so their names, which follow the
// language of the app, are matched here. The palette only finds and jumps: it changes no data (REQ-16).
import { invoke, errorText } from '../shared/ipc.js';
import { $, h } from '../shared/dom.js';
import { currentLanguage, t, tn } from '../shared/i18n.js';
import { platformShortcuts } from '../shared/platform.js';
import { openPage, reveal } from '../shared/reveal.js';

/** Results in all, and per group before it is expanded (CSD-039 REQ-7). */
const TOTAL = 50;
const GROUP_SIZE = 5;
/** How long typing has to pause before Rust is asked again. */
const TYPING_DELAY_MS = 150;

/** The pages in the order of the left pane, with Settings last (REQ-5): section, English name, English group. */
const PAGES = [
  ['dashboard', 'Dashboard', 'Overview'],
  ['update', 'Update', 'Overview'],
  ['household', 'Household', 'Overview'],
  ['income', 'Income', 'Finance'],
  ['expenses', 'Expenses', 'Finance'],
  ['transactions', 'Transactions', 'Finance'],
  ['bank', 'Bank accounts', 'Wealth'],
  ['investments', 'Investments', 'Wealth'],
  ['houses', 'Houses', 'Wealth'],
  ['debts', 'Debts', 'Liabilities'],
  ['net-worth', 'Net worth', 'Insights'],
  ['ratios', 'Ratios', 'Insights'],
  ['insights', 'Charts', 'Insights'],
  ['settings', 'Settings', null],
];

/** The English name of each kind, singular on its row and plural on its group heading. */
const KINDS = {
  page: ['Page', 'Pages'],
  person: ['Person', 'People'],
  job: ['Job', 'Jobs'],
  paycheck: ['Paycheck or statement', 'Paychecks and statements'],
  investment_account: ['Investment account', 'Investment accounts'],
  investment_statement: ['Investment balance', 'Investment balances'],
  bank_account: ['Bank account', 'Bank accounts'],
  bank_entry: ['Bank balance', 'Bank balances'],
  house: ['House', 'Houses'],
  house_valuation: ['House valuation', 'House valuations'],
  debt: ['Debt', 'Debts'],
  debt_statement: ['Debt balance', 'Debt balances'],
  expense: ['Expense', 'Expenses'],
  transaction_account: ['Transaction account', 'Transaction accounts'],
  category: ['Category', 'Categories'],
  rule: ['Rule', 'Rules'],
  transaction: ['Transaction', 'Transactions'],
  budget: ['Budget', 'Budgets'],
};

const STATUSES = { sold: 'Sold', settled: 'Settled' };

/** Lower case and no accents, so "CAFE" finds "Café" (REQ-6). */
const fold = (text) => text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();

/** The groups drawn now: `{ kind, total, results, all }`, where `all` is a group that is fully shown. */
let model = [];
/** The options drawn now, in order: a result or the "N more" line of a group. */
let options = [];
let active = 0;
let request = 0;
let typingTimer = null;
/** Whether typing has changed the query since the groups were drawn. */
let pending = false;
let previousFocus = null;
let nextId = 0;

const dialog = () => $('quick-search-dialog');
const input = () => $('quick-search-input');
const isOpen = () => dialog().open;

const pageResults = (words) =>
  PAGES.filter(([, name]) => words.every((word) => fold(t(name)).includes(word))).map(([section, name, group]) => ({
    kind: 'page',
    id: section,
    name: t(name),
    detail: group === null ? null : t(group),
    detail_is_label: true,
    status: null,
  }));

const count = (number) => number.toLocaleString(currentLanguage() === 'nl' ? 'nl-NL' : 'en-US');

function optionOf(result) {
  const label = KINDS[result.kind][0];
  const detail = result.detail === null ? null : result.detail_is_label ? t(result.detail) : result.detail;
  return h(
    'div',
    { role: 'option', id: `quick-search-option-${nextId++}`, class: 'quick-search-option', 'aria-selected': 'false' },
    h('span', { class: 'quick-search-name' }, result.name),
    detail ? h('span', { class: 'quick-search-detail' }, detail) : null,
    result.status ? h('span', { class: 'badge' }, t(STATUSES[result.status])) : null,
    h('span', { class: 'quick-search-kind' }, t(label)),
  );
}

function moreOf(group) {
  const more = group.total - group.results.length;
  return h('div', { role: 'option', id: `quick-search-option-${nextId++}`, class: 'quick-search-option quick-search-more', 'aria-selected': 'false' }, t('{count} more', { count: count(more) }));
}

/** Draws the model; `select` is the option to select, the first one by default. */
function draw(select = 0) {
  options = [];
  const groups = model.map((group) => {
    const title = h('div', { class: 'quick-search-group-title', id: `quick-search-group-${nextId++}` }, t(KINDS[group.kind][1]));
    const rows = group.results.map((result) => {
      const element = optionOf(result);
      options.push({ element, result });
      return element;
    });
    if (group.total > group.results.length) {
      const element = moreOf(group);
      options.push({ element, group });
      rows.push(element);
    }
    return h('div', { role: 'group', 'aria-labelledby': title.id }, title, ...rows);
  });
  $('quick-search-results').replaceChildren(...groups);
  const none = options.length === 0 && input().value.trim() !== '';
  $('quick-search-message').hidden = !none;
  if (none) $('quick-search-message').textContent = t('No results for "{query}"', { query: input().value.trim() });
  options.forEach(({ element }, index) => element.addEventListener('click', () => activate(index)));
  setActive(Math.min(select, options.length - 1));
  const shown = options.filter(({ result }) => result).length;
  $('quick-search-live').textContent = input().value.trim() === '' ? '' : tn('{count} result', '{count} results', shown);
}

function setActive(index) {
  active = Math.max(index, 0);
  options.forEach(({ element }, i) => element.setAttribute('aria-selected', String(i === active)));
  const current = options[active]?.element;
  if (current) {
    input().setAttribute('aria-activedescendant', current.id);
    current.scrollIntoView?.({ block: 'nearest' });
  } else {
    input().removeAttribute('aria-activedescendant');
  }
}

/** Asks for the groups that match what is typed, and draws them. Pages are matched here, the records by Rust. */
async function run() {
  pending = false;
  clearTimeout(typingTimer);
  const mine = ++request;
  const query = input().value;
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    const results = pageResults([]);
    model = [{ kind: 'page', total: results.length, results }];
    draw();
    return;
  }
  const pages = pageResults(words);
  const shownPages = pages.slice(0, GROUP_SIZE);
  let records = [];
  try {
    records = (await invoke('search', { query, limit: Math.max(1, TOTAL - shownPages.length) })).groups;
  } catch (error) {
    if (mine !== request) return;
    // The pages need no search, so they stay while the records could not be searched.
    model = pages.length > 0 ? [{ kind: 'page', total: pages.length, results: shownPages }] : [];
    draw();
    $('quick-search-message').hidden = false;
    $('quick-search-message').textContent = errorText(error);
    return;
  }
  if (mine !== request) return;
  model = [...(pages.length > 0 ? [{ kind: 'page', total: pages.length, results: shownPages }] : []), ...records];
  draw();
}

/** Shows up to 50 results of one group (REQ-10). */
async function expand(group) {
  const mine = ++request;
  const first = group.results.length;
  let results;
  if (group.kind === 'page') {
    results = pageResults(fold(input().value).split(/\s+/).filter(Boolean));
  } else {
    try {
      const answer = await invoke('search', { query: input().value, limit: TOTAL, kind: group.kind });
      results = answer.groups[0]?.results ?? group.results;
      group.total = answer.groups[0]?.total ?? group.total;
    } catch (error) {
      if (mine === request) {
        $('quick-search-message').hidden = false;
        $('quick-search-message').textContent = errorText(error);
      }
      return;
    }
  }
  if (mine !== request) return;
  group.results = results;
  if (group.kind === 'page') group.total = results.length;
  draw();
  // The selection moves to the first of the new rows (AC-10.2).
  const start = options.findIndex(({ result }) => result !== undefined && result === group.results[first]);
  if (start >= 0) setActive(start);
}

async function activate(index) {
  const option = options[index];
  if (!option) return;
  if (option.group) {
    await expand(option.group);
    return;
  }
  const { result } = option;
  if (result.kind === 'page') {
    close({ restoreFocus: false });
    openPage(result.id);
    return;
  }
  if (await reveal(result.kind, result.id)) {
    close({ restoreFocus: false });
    return;
  }
  // The record was deleted in between (REQ-17): the palette stays and searches again.
  await run();
  $('quick-search-message').hidden = false;
  $('quick-search-message').textContent = t('That record no longer exists.');
}

/** Closes the palette and, unless a jump happened, puts the focus back where it was (REQ-2). */
export function closeQuickSearch({ restoreFocus = true } = {}) {
  close({ restoreFocus });
}

function close({ restoreFocus = true } = {}) {
  clearTimeout(typingTimer);
  pending = false;
  request += 1;
  if (isOpen()) dialog().close();
  if (restoreFocus) previousFocus?.focus?.();
  previousFocus = null;
}

function open() {
  previousFocus = document.activeElement;
  input().value = '';
  input().setAttribute('aria-label', t('Search pages and records'));
  input().setAttribute('placeholder', t('Search pages and records'));
  dialog().setAttribute('aria-label', t('Quick search'));
  $('quick-search-message').hidden = true;
  model = [];
  options = [];
  dialog().showModal();
  input().focus();
  run();
}

/** ⌘K: opens the palette, or closes it when it is open. It does not open over another dialog (REQ-3). */
export function toggleQuickSearch() {
  if (isOpen()) {
    close();
    return;
  }
  if (document.querySelector('dialog[open]')) return;
  open();
}

export function initQuickSearch() {
  // The search field in the page header (REQ-22) opens the palette like the shortcut, and names the shortcut of the platform.
  const launcher = document.getElementById('search-launcher');
  if (launcher) {
    launcher.addEventListener('click', toggleQuickSearch);
    launcher.querySelector('.search-launcher-keys').textContent = platformShortcuts('⌘K');
  }
  input().addEventListener('input', () => {
    clearTimeout(typingTimer);
    pending = true;
    typingTimer = setTimeout(run, TYPING_DELAY_MS);
  });
  input().addEventListener('keydown', (event) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
    if (step !== undefined) {
      event.preventDefault();
      if (options.length > 0) setActive((active + step + options.length) % options.length);
    } else if (event.key === 'Home' && options.length > 0) {
      event.preventDefault();
      setActive(0);
    } else if (event.key === 'End' && options.length > 0) {
      event.preventDefault();
      setActive(options.length - 1);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      // A word typed just now is searched first, so Enter acts on what is shown for it.
      if (pending) run().then(() => activate(0));
      else activate(active);
    }
  });
  // Esc closes the dialog natively; the focus goes back (REQ-2).
  dialog().addEventListener('close', () => {
    clearTimeout(typingTimer);
    request += 1;
  });
  dialog().addEventListener('cancel', () => previousFocus?.focus?.());
  // A click outside the palette closes it (REQ-2).
  dialog().addEventListener('click', (event) => {
    if (event.target === dialog()) close();
  });
}
