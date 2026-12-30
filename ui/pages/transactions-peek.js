// The peek behind a transaction count of a rule or a category (CSD-032 REQ-39): a read-only dialog. Rust selects,
// orders and counts the transactions; this file shows them.
import { invoke } from '../shared/ipc.js';
import { $, h } from '../shared/dom.js';
import { formatAmount, formatDate } from '../shared/format.js';
import { t, tn } from '../shared/i18n.js';
import { accountName, run } from './transactions-shared.js';

/** How many rows are shown first, and how many "Load more" adds. */
const PAGE_ROWS = 200;

/** What the dialog shows now: the command and its id argument, and how many rows. */
let shown = null;
/** The number of the latest request; an older answer that arrives later is dropped. */
let request = 0;

/** The count of a row: a button that opens the peek, or plain text while there is nothing to show. */
export function peekCount(count, name, command, args) {
  const text = tn('{count} transaction', '{count} transactions', count);
  if (count === 0) return text;
  const button = h(
    'button',
    { type: 'button', class: 'item-link peek-link', 'aria-label': t('Show the transactions of {name}', { name }) },
    text,
  );
  button.addEventListener('click', () => {
    shown = { command, args, name, limit: PAGE_ROWS };
    run(load);
  });
  return button;
}

const row = (transaction) =>
  h(
    'tr',
    {},
    h('th', { scope: 'row' }, formatDate(transaction.date)),
    h('td', { class: 'wrap' }, transaction.counterparty_name || transaction.description),
    h('td', { class: 'wrap' }, accountName(transaction.account_id)),
    h('td', { class: 'num' }, formatAmount(transaction.amount)),
  );

/** Loads the rows of `shown` and shows them in the dialog, opening it if needed. */
async function load() {
  request += 1;
  const mine = request;
  const { command, args, name, limit } = shown;
  const list = await invoke(command, { ...args, limit });
  if (mine !== request) return;
  $('transaction-peek-title').textContent = t('Transactions of {name}', { name });
  $('transaction-peek-count').textContent = tn('{count} transaction', '{count} transactions', list.count);
  $('transaction-peek-rows').replaceChildren(...list.rows.map(row));
  $('transaction-peek-more').hidden = list.rows.length >= list.count;
  const dialog = $('transaction-peek-dialog');
  if (!dialog.open) {
    dialog.showModal();
    // A new peek starts at the top.
    $('transaction-peek-wrap').scrollTop = 0;
  }
}

export function initTransactionPeek() {
  $('transaction-peek-more').addEventListener('click', () => {
    shown.limit += PAGE_ROWS;
    run(load);
  });
}
