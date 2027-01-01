// Bank accounts: accounts with a monthly or yearly entry, each a closing balance and a note (CSD-009).
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showError, showToast, setHint, submitOnce } from '../shared/dom.js';
import { amountForInput, formatAmount, noteSummary } from '../shared/format.js';
import { t } from '../shared/i18n.js';
import { createStatementFilter, renderFilteredTable } from '../shared/statement-filter.js';
import { openDialog, saveDialog, deleteWithConfirm } from '../shared/crud.js';
import { createRecordForm } from '../shared/record-form.js';
import { accountRow, latestAmount, numCell, recordActions, renderTable, rowHeader, showTotal, toggleEmpty, showFigures } from '../shared/list-rows.js';
import { onReveal, revealKey } from '../shared/reveal.js';
import { initViews, openItemId } from '../shared/views.js';
import { createOwnersBlock, loadOwners, shareTag } from '../shared/owners.js';
import { createBox3Field, loadBox3Marks } from '../shared/box3.js';

let accounts = [];
/** The owner shares of the accounts by account id, loaded with the list (CSD-041 REQ-10). */
let ownersById = {};
const ownersBlock = createOwnersBlock('bank-account-owners');
const box3Field = createBox3Field('bank-account-box3');
let box3Marks = null;
let onChanged = async () => {};

// ---- Rendering ----

function renderAccounts(overview) {
  accounts = overview.accounts;
  const hasAccounts = accounts.length > 0;
  toggleEmpty('bank-empty', 'bank-content', hasAccounts);
  $('bank-account-list').replaceChildren(
    ...accounts.map((account) =>
      accountRow({
        name: account.name,
        item: account.id,
        reveal: revealKey('bank_account', account.id),
        meta: account.period,
        tag: shareTag(ownersById[account.id]),
        amount: latestAmount(account.latest_balance, account.latest_period),
        note: account.note,
        edit: { label: t('Edit {name}', { name: account.name }), onClick: () => openAccountDialog(account) },
        remove: { label: t('Delete {name}', { name: account.name }), onClick: () => deleteAccount(account) },
      }),
    ),
  );
  showTotal('bank-account-total', 'bank-account-total-value', overview.total, hasAccounts);
}

/** The headline figures of the landing page: the total and the newest years, as Rust added them up. */
function renderFigures(overview, totals) {
  showFigures('bank-figures', [
    [t('Total now'), overview.total === null ? '—' : formatAmount(overview.total)],
    ...totals.slice(0, 2).map((total) => [t('End of {year}', { year: total.year }), formatAmount(total.closing_balance)]),
  ]);
}

/** Yearly totals over all accounts, as returned by Rust (CSD-009 REQ-19). */
function renderTotals(totals) {
  renderTable({ empty: 'bank-totals-empty', table: 'bank-totals-table', body: 'bank-totals-rows' }, totals, (total) =>
    h('tr', {}, rowHeader(String(total.year)), numCell(formatAmount(total.closing_balance))),
  );
}

const entryFilter = createStatementFilter({
  periodHost: 'bank-entry-period-filter',
  entityHost: 'bank-entry-entity-filter',
  entityTitle: 'Account',
  entities: () => accounts.filter((account) => account.entry_count > 0).map((account) => ({ id: account.id, label: account.name })),
  onChange: () => reloadEntries().catch((error) => showToast(errorText(error))),
});

/** Loads the entries through the filter and shows them (CSD-028). */
async function reloadEntries() {
  showEntries(await entryFilter.load('list_bank_entries', (rows) => rows.length));
}

function showEntries({ result, hasData }) {
  entryFilter.show(hasData);
  renderEntries(result, hasData);
}

function renderEntries(entries, hasData) {
  renderFilteredTable({ empty: 'bank-entries-empty', nomatch: 'bank-entries-nomatch', table: 'bank-entries-table', body: 'bank-entries-rows' }, { rows: entries, hasData }, (e) =>
    h(
      'tr',
      { 'data-reveal': revealKey('bank_entry', `${e.account_id}|${e.period}`) },
      rowHeader(e.period),
      h('td', { class: 'wrap' }, e.account_name),
      numCell(formatAmount(e.balance)),
      h('td', { class: 'note-cell' }, noteSummary(e.note)),
      recordActions({
        edit: { label: t('Edit {account} {period}', { account: e.account_name, period: e.period }), onClick: () => entryForm.open(e) },
        remove: { label: t('Delete {account} {period}', { account: e.account_name, period: e.period }), onClick: () => deleteEntry(e) },
      }),
    ),
  );
}

/** Reloads everything from Rust. */
export async function reloadBankOverview() {
  const [overview, owners, marks] = await Promise.all([invoke('list_bank_accounts'), loadOwners('bank_account'), loadBox3Marks()]);
  box3Marks = marks;
  ownersById = owners;
  renderAccounts(overview);
  if (overview.accounts.length === 0) {
    entryFilter.show(false);
    return;
  }
  const [totals, loaded] = await Promise.all([invoke('yearly_bank_totals'), entryFilter.load('list_bank_entries', (rows) => rows.length)]);
  renderFigures(overview, totals);
  renderTotals(totals);
  showEntries(loaded);
}

async function changed() {
  await reloadBankOverview();
  await onChanged();
}

// ---- Account dialog ----

let editingAccount = null;

function openAccountDialog(account) {
  editingAccount = account;
  openDialog({
    dialog: 'bank-account-dialog',
    form: 'bank-account-form',
    error: 'bank-account-error',
    title: 'bank-account-dialog-title',
    titleText: account ? t('Edit account') : t('Add account'),
    focus: 'name',
    fill(form) {
      // The entry period is locked once the account has entries (CSD-009 REQ-5).
      const locked = Boolean(account && account.entry_count > 0);
      form.elements.period.disabled = locked;
      setHint('bank-account-period-hint', locked);
      if (account) {
        form.elements.note.value = account.note ?? '';
        form.elements.name.value = account.name;
        form.elements.period.value = account.period;
      }
      ownersBlock.fill(account ? ownersById[account.id] : null);
      box3Field.fill(box3Marks, account?.id);
    },
  });
}

function submitAccount() {
  const form = $('bank-account-form');
  const input = { name: form.elements.name.value, note: form.elements.note.value };
  if (!form.elements.period.disabled) {
    input.period = form.elements.period.value;
  }
  return saveDialog({
    dialog: 'bank-account-dialog',
    error: 'bank-account-error',
    changed,
    save: () =>
      editingAccount
        ? invoke('update_bank_account', { accountId: editingAccount.id, input, owners: ownersBlock.read(), ...box3Field.args() })
        : invoke('create_bank_account', { input, owners: ownersBlock.read(), ...box3Field.args() }),
  });
}

function deleteAccount(account) {
  return deleteWithConfirm({
    title: t('Delete {name}?', { name: account.name }),
    message: t('This account and all its balances will be deleted.'),
    confirmLabel: t('Delete account'),
    command: 'delete_bank_account',
    args: { accountId: account.id },
    changed,
  });
}

// ---- Entry dialog ----

const entryForm = createRecordForm({
  form: 'bank-entry-form',
  dialog: 'bank-entry-dialog',
  title: 'bank-entry-dialog-title',
  error: 'bank-entry-error',
  periodLabel: 'bank-entry-period-label',
  copy: 'bank-entry-copy',
  parentField: 'account_id',
  parents: () => accounts,
  valueFields: ['balance', 'note'],
  focusField: 'balance',
  titleText: (entry) => (entry ? t('Edit balance {period}', { period: entry.period }) : t('Add balance')),
});

function submitEntry() {
  const form = $('bank-entry-form');
  const args = {
    accountId: form.elements.account_id.value,
    period: form.elements.period.value,
    balance: form.elements.balance.value,
    note: form.elements.note.value,
  };
  const editing = entryForm.editing;
  return saveDialog({
    dialog: 'bank-entry-dialog',
    error: 'bank-entry-error',
    changed,
    save: () =>
      editing
        ? // The entry is found by its current period; the field holds the new one (CSD-009 REQ-12).
          invoke('update_bank_entry', { ...args, period: editing.period, newPeriod: args.period })
        : invoke('add_bank_entry', args),
  });
}

/** Fills the balance from the latest entry of the account chosen in the form (CSD-009 REQ-15). */
async function copyPrevious() {
  const form = $('bank-entry-form');
  try {
    const prefill = await invoke('copy_previous_bank_entry', { accountId: form.elements.account_id.value });
    form.elements.balance.value = amountForInput(prefill.balance);
    form.elements.note.value = '';
  } catch (error) {
    showError('bank-entry-error', error);
  }
}

function deleteEntry(entry) {
  return deleteWithConfirm({
    title: t('Delete the balance of {period}?', { period: entry.period }),
    message: t('The balance of {period} of {account} and its note will be deleted.', { period: entry.period, account: entry.account_name }),
    confirmLabel: t('Delete balance'),
    command: 'delete_bank_entry',
    args: { accountId: entry.account_id, period: entry.period },
    changed,
  });
}

export function initBankOverview({ onChanged: callback }) {
  onChanged = callback;
  $('bank-account-add').addEventListener('click', () => openAccountDialog(null));
  $('bank-account-add-first').addEventListener('click', () => openAccountDialog(null));
  submitOnce($('bank-account-form'), submitAccount);
  $('bank-entry-add').addEventListener('click', () => {
    entryForm.open();
    // On the page of one item the dialog starts on it.
    const item = openItemId('bank');
    if (item === null) return;
    $('bank-entry-form').elements.account_id.value = item;
    entryForm.apply({ resetPeriod: true });
  });
  initViews('bank', {
    landing: ['accounts', 'totals', 'entries'],
    compact: ['totals', 'entries'],
    views: { totals: ['totals'], entries: ['entries'] },
    item: { list: 'bank-account-list', records: 'entries', filter: entryFilter },
  });
  $('bank-entry-copy').addEventListener('click', copyPrevious);
  submitOnce($('bank-entry-form'), submitEntry);
  $('bank-entry-form').elements.account_id.addEventListener('change', () => entryForm.apply({ resetPeriod: true }));
}

// A filter that hides the record is cleared when the quick search jumps to it (CSD-039 REQ-11).
onReveal('bank_entry', () => entryFilter.reset());
