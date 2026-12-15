// The dialog "Add transaction" / "Edit transaction": a transaction typed by hand, cash payments included
// (CSD-032 REQ-37). Rust checks every field and decides the category; this file shows the dialog and sends what
// the user typed.
import { invoke } from '../shared/ipc.js';
import { $, h, submitOnce } from '../shared/dom.js';
import { amountForInput, formatDate } from '../shared/format.js';
import { t } from '../shared/i18n.js';
import { openDialog, saveDialog } from '../shared/crud.js';
import { state, changed } from './transactions-shared.js';

/** The value of the category choice that lets the rules decide, and of the built-in Uncategorized (CSD-032 section 5). */
const AUTOMATIC = 'automatic';
const UNCATEGORIZED = 'uncategorized';

/** The transaction being edited, or `null` while adding. */
let editing = null;

/** Today as the user types a date, `dd/mm/yyyy`. */
function today() {
  const now = new Date();
  const part = (value, length) => String(value).padStart(length, '0');
  return `${part(now.getDate(), 2)}/${part(now.getMonth() + 1, 2)}/${now.getFullYear()}`;
}

/** Enables "Add transaction" only while there is an account to add it to (REQ-37). */
export function renderAddTransaction() {
  const button = $('transaction-add');
  const none = state.accounts.length === 0;
  button.disabled = none;
  button.title = none ? t('Add an account first') : '';
}

/** Opens the dialog for a new transaction, or for `transaction` to edit it. */
export function openTransactionDialog(transaction = null) {
  editing = transaction;
  openDialog({
    dialog: 'transaction-dialog',
    form: 'transaction-form',
    error: 'transaction-error',
    title: 'transaction-dialog-title',
    titleText: transaction ? t('Edit transaction') : t('Add transaction'),
    focus: transaction ? 'date' : 'account',
    fill(form) {
      const accounts = state.accounts.map((account) => h('option', { value: account.id }, account.name));
      form.elements.account.replaceChildren(...(transaction || accounts.length === 1 ? [] : [h('option', { value: '', disabled: true, selected: true }, t('Choose an account'))]), ...accounts);
      form.elements.category.replaceChildren(
        ...(transaction ? [] : [h('option', { value: AUTOMATIC }, t('Automatic'))]),
        h('option', { value: UNCATEGORIZED }, t('Uncategorized')),
        ...state.categories.map((category) => h('option', { value: category.id }, category.name)),
      );
      if (transaction) {
        form.elements.account.value = transaction.account_id;
        form.elements.account.disabled = true;
        form.elements.date.value = formatDate(transaction.date);
        form.elements.amount.value = amountForInput(transaction.amount);
        form.elements.counterparty.value = transaction.counterparty_name;
        form.elements.description.value = transaction.description;
        form.elements.category.value = transaction.category_id ?? UNCATEGORIZED;
      } else {
        form.elements.account.disabled = false;
        form.elements.date.value = today();
        form.elements.category.value = AUTOMATIC;
      }
    },
  });
}

function submitTransaction() {
  const form = $('transaction-form');
  const fields = {
    date: form.elements.date.value,
    amount: form.elements.amount.value,
    counterpartyName: form.elements.counterparty.value,
    description: form.elements.description.value,
    category: form.elements.category.value,
  };
  return saveDialog({
    dialog: 'transaction-dialog',
    error: 'transaction-error',
    changed,
    save: () =>
      editing
        ? invoke('edit_transaction', { transactionId: editing.id, ...fields })
        : invoke('add_transaction', { accountId: form.elements.account.value, ...fields }),
  });
}

export function initTransactionEntry() {
  $('transaction-add').addEventListener('click', () => openTransactionDialog(null));
  submitOnce($('transaction-form'), submitTransaction);
}
