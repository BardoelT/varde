// Debts: debts with a monthly or yearly statement, each a remaining balance and a note (CSD-011).
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showError, setHint, submitOnce, confirmAction, showToast } from '../shared/dom.js';
import { amountForInput, formatAmount, formatDate, noteSummary } from '../shared/format.js';
import { askSettlements } from '../shared/settle.js';
import { t } from '../shared/i18n.js';
import { createStatementFilter, renderFilteredTable } from '../shared/statement-filter.js';
import { openDialog, saveDialog, deleteWithConfirm } from '../shared/crud.js';
import { createRecordForm } from '../shared/record-form.js';
import { accountRow, latestAmount, numCell, recordActions, renderTable, rowHeader, showTotal, toggleEmpty, showFigures } from '../shared/list-rows.js';
import { onReveal, revealKey } from '../shared/reveal.js';
import { initViews, openItemId } from '../shared/views.js';
import { initActiveOnly } from '../shared/active-only.js';
import { createOwnersBlock, loadOwners, shareTag } from '../shared/owners.js';
import { createBox3Field, loadBox3Marks } from '../shared/box3.js';

let debts = [];
let houses = [];
/** The owner shares of the debts and of the houses by id, loaded with the lists (CSD-041 REQ-8, REQ-10). */
let ownersById = {};
let houseOwnersById = {};
const ownersBlock = createOwnersBlock('debt-owners');
const box3Field = createBox3Field('debt-box3');
let box3Marks = null;
let onChanged = async () => {};
/** The button "Active only" of the list. */
let activeOnly = null;

/** An amount that Rust may leave out (a change or a repaid amount of none): a dash then. */
function optionalAmount(value) {
  return value === null ? '—' : formatAmount(value);
}

// ---- Rendering ----

/** The settlement badge of a settled debt, else Repaid while the latest balance is 0.00 (CSD-011 REQ-26). */
function debtBadge(debt) {
  if (debt.settlement) return h('span', { class: 'badge' }, `${t(debt.settlement.outcome)} ${formatAmount(debt.settlement.amount)}`);
  return debt.repaid ? h('span', { class: 'badge' }, t('Repaid')) : '';
}

function renderDebts(overview) {
  debts = overview.debts;
  const hasDebts = debts.length > 0;
  toggleEmpty('debts-empty', 'debts-content', hasDebts);
  $('debt-list').replaceChildren(
    ...debts.map((debt) =>
      accountRow({
        name: debt.name,
        item: debt.id,
        reveal: revealKey('debt', debt.id),
        // Only what Rust marks as ended is inactive (REQ-37).
        active: debt.active !== false,
        meta: [`${t(debt.category)} · ${t(debt.period)}${debt.house_name ? ` · ${debt.house_name}` : ''} `, debtBadge(debt)],
        tag: shareTag(ownersById[debt.id]),
        amount: latestAmount(debt.latest_balance, debt.latest_period),
        note: debt.note,
        edit: { label: t('Edit {name}', { name: debt.name }), onClick: () => openDebtDialog(debt) },
        remove: { label: t('Delete {name}', { name: debt.name }), onClick: () => deleteDebt(debt) },
      }),
    ),
  );
  showTotal('debt-total', 'debt-total-value', overview.total, hasDebts);
  activeOnly.render();
}

/** The headline figures of the landing page: the total and the newest year, as Rust added them up. */
function renderFigures(overview, totals) {
  const [newest] = totals;
  showFigures('debts-figures', [
    [t('Total debt'), overview.total === null ? '—' : formatAmount(overview.total)],
    ...(newest ? [[t('Repaid in {year}', { year: newest.year }), optionalAmount(newest.repaid)]] : []),
  ]);
}

/** Yearly totals over all debts, as returned by Rust (CSD-011 REQ-19). */
function renderTotals(totals) {
  renderTable({ empty: 'debt-totals-empty', table: 'debt-totals-table', body: 'debt-totals-rows' }, totals, (total) =>
    h(
      'tr',
      {},
      rowHeader(String(total.year)),
      numCell(formatAmount(total.closing_balance)),
      numCell(optionalAmount(total.repaid)),
    ),
  );
}

/** The Opening row of a debt: read-only, the opening date and amount, never a statement (CSD-011 REQ-33). */
function openingRow(s) {
  return h(
    'tr',
    { class: 'opening-row' },
    rowHeader(formatDate(s.period)),
    h('td', { class: 'wrap' }, s.debt_name),
    numCell(formatAmount(s.balance)),
    numCell('—'),
    h('td', { class: 'note-cell' }, t('Opening')),
    recordActions({ locked: true }),
  );
}

const statementsFilter = createStatementFilter({
  periodHost: 'debt-statement-period-filter',
  entityHost: 'debt-statement-entity-filter',
  entityTitle: 'Debt',
  entities: () => debts.map((debt) => ({ id: debt.id, label: debt.name })),
  onChange: () => reloadStatements().catch((error) => showToast(errorText(error))),
});

/** Loads the rows through the filter and shows them (CSD-028). */
async function reloadStatements() {
  showStatements(await statementsFilter.load('list_debt_statements', (rows) => rows.length));
}

function showStatements({ result, hasData }) {
  statementsFilter.show(hasData);
  renderStatements(result, hasData);
}

function renderStatements(statements, hasData) {
  renderFilteredTable({ empty: 'debt-statements-empty', nomatch: 'debt-statements-nomatch', table: 'debt-statements-table', body: 'debt-statements-rows' }, { rows: statements, hasData }, (s) =>
    s.opening ? openingRow(s) : h(
      'tr',
      { 'data-reveal': revealKey('debt_statement', `${s.debt_id}|${s.period}`) },
      rowHeader(s.period),
      h('td', { class: 'wrap' }, s.debt_name),
      numCell(formatAmount(s.balance)),
      numCell(optionalAmount(s.change)),
      h(
        'td',
        { class: 'note-cell' },
        noteSummary(s.note),
        s.settlement && s.outcome ? h('span', { class: 'badge' }, t(s.outcome)) : '',
      ),
      // A statement of a settled debt, from its settlement period on, cannot change (CSD-026 REQ-14).
      recordActions({
        locked: s.locked,
        edit: { label: t('Edit {name} {period}', { name: s.debt_name, period: s.period }), onClick: () => statementForm.open(s) },
        remove: { label: t('Delete {name} {period}', { name: s.debt_name, period: s.period }), onClick: () => deleteStatement(s) },
      }),
    ),
  );
}

/** The Opening row counts as an entry, so the note shows only for a table of at most one row (CSD-011 REQ-21). */
function showStatementsNote(statements) {
  if (statementsFilter.payload()) return;
  $('debt-statements-empty').hidden = statements.length > 1;
}

/** Reloads everything from Rust. */
export async function reloadDebtsOverview() {
  // The houses of the form are all houses, also those where the chosen person owns nothing.
  const [overview, houseOverview, owners, houseOwners, marks] = await Promise.all([
    invoke('list_debts'),
    invoke('list_houses', { person: null }),
    loadOwners('debt'),
    loadOwners('house'),
    loadBox3Marks(),
  ]);
  box3Marks = marks;
  houses = houseOverview.houses;
  ownersById = owners;
  houseOwnersById = houseOwners;
  renderDebts(overview);
  if (overview.debts.length === 0) {
    statementsFilter.show(false);
    return;
  }
  const [totals, loaded] = await Promise.all([invoke('yearly_debt_totals'), statementsFilter.load('list_debt_statements', (rows) => rows.length)]);
  renderFigures(overview, totals);
  renderTotals(totals);
  showStatements(loaded);
  showStatementsNote(loaded.result);
}

async function changed() {
  await reloadDebtsOverview();
  await onChanged();
}

// ---- Debt dialog ----

let editingDebt = null;

/** The House dropdown: no house and all houses, a sold one marked (CSD-020 REQ-30). */
function fillHouseChoices(debt) {
  const form = $('debt-form');
  const select = form.elements.house_id;
  select.replaceChildren(
    h('option', { value: '' }, t('No house')),
    ...houses.map((house) => h('option', { value: house.id }, house.held ? house.name : t('{name} (sold)', { name: house.name }))),
  );
  select.value = debt?.house_id ?? '';
  // The link of a settled debt, or of a debt whose house is sold, cannot change (CSD-020 REQ-16, CSD-026 REQ-6).
  const locked = Boolean(debt && (debt.settlement || (debt.house_id && !houses.find((house) => house.id === debt.house_id)?.held)));
  select.disabled = locked;
  form.elements.category.disabled = locked && Boolean(debt.house_id);
  setHint('debt-house-hint', locked);
  applyCategory();
}

/**
 * Choosing a house for a debt fills the shares with those of the house; they stay editable (CSD-041 REQ-8).
 * Rust does the same when the form sends no shares, so a project with one person needs nothing here.
 */
function followHouse() {
  const houseId = $('debt-form').elements.house_id.value;
  if (houseId && ownersBlock.shown && houseOwnersById[houseId]) ownersBlock.set(houseOwnersById[houseId]);
}

/** The House dropdown shows only for a Mortgage or a Loan (CSD-020 REQ-30). */
function applyCategory() {
  const form = $('debt-form');
  const linkable = ['Mortgage', 'Loan'].includes(form.elements.category.value);
  $('debt-house-field').hidden = !linkable;
  if (!linkable) form.elements.house_id.value = '';
}

function openDebtDialog(debt) {
  editingDebt = debt;
  openDialog({
    dialog: 'debt-dialog',
    form: 'debt-form',
    error: 'debt-error',
    title: 'debt-dialog-title',
    titleText: debt ? t('Edit debt') : t('Add debt'),
    focus: 'name',
    fill(form) {
      // The statement period is locked once the debt has statements (CSD-011 REQ-5).
      const locked = Boolean(debt && debt.statement_count > 0);
      form.elements.period.disabled = locked;
      setHint('debt-period-hint', locked);
      if (debt) {
        form.elements.note.value = debt.note ?? '';
        form.elements.name.value = debt.name;
        form.elements.period.value = debt.period;
        form.elements.category.value = debt.category;
        form.elements.opening_date.value = formatDate(debt.opening_date);
        form.elements.opening_amount.value = amountForInput(debt.opening_amount);
      }
      fillHouseChoices(debt);
      fillClosing(form, debt);
      ownersBlock.fill(debt ? ownersById[debt.id] : null);
      box3Field.fill(box3Marks, debt?.id);
    },
  });
}

/**
 * The closing fields show the settlement of the debt and are editable for every debt, linked or not. While
 * the closing is one a sale made, a hint says that changing it makes it a manual closing (CSD-011 REQ-34,
 * CSD-026 REQ-17).
 */
function fillClosing(form, debt) {
  const settlement = debt?.settlement ?? null;
  form.elements.closing_date.value = settlement ? formatDate(settlement.date) : '';
  form.elements.closing_amount.value = amountForInput(settlement ? settlement.amount : '');
  form.elements.closing_outcome.value = settlement ? settlement.outcome : '';
  const bySale = settlement?.origin === 'Sale' && Boolean(debt.house_id);
  $('debt-closing-hint').textContent = bySale
    ? t('Set by the sale of {name}. Changing it makes it a manual closing.', { name: debt.house_name ?? '' })
    : '';
  setHint('debt-closing-hint', bySale);
}

/** Whether the closing fields of the form are all empty. */
function closingEmpty(form) {
  return ['closing_date', 'closing_amount', 'closing_outcome'].every((name) => form.elements[name].value.trim() === '');
}

function submitDebt() {
  const form = $('debt-form');
  const category = form.elements.category.value;
  const input = {
    name: form.elements.name.value,
    category,
    house_id: ['Mortgage', 'Loan'].includes(category) ? form.elements.house_id.value : '',
    opening_date: form.elements.opening_date.value,
    opening_amount: form.elements.opening_amount.value,
    note: form.elements.note.value,
    closing: {
      date: form.elements.closing_date.value,
      amount: form.elements.closing_amount.value,
      outcome: form.elements.closing_outcome.value,
    },
  };
  if (!form.elements.period.disabled) {
    input.period = form.elements.period.value;
  }
  return saveDialog({
    dialog: 'debt-dialog',
    error: 'debt-error',
    changed,
    async save() {
      // Linking to a house that is already sold settles the debt: Repaid or Cancelled (CSD-020 REQ-17).
      const chosen = houses.find((house) => house.id === input.house_id);
      if (editingDebt && chosen && !chosen.held && editingDebt.house_id !== chosen.id) {
        const open = await invoke('debt_open_balance', { debtId: editingDebt.id, houseId: chosen.id });
        if (open) {
          const choices = await askSettlements([open]);
          if (choices === null) return false;
          input.settlement = choices[0].outcome;
        }
      }
      // Clearing a closing, whoever made it, also removes its settlement statement (CSD-026 REQ-16).
      if (editingDebt?.settlement && closingEmpty(form)) {
        const confirmed = await confirmAction({
          title: t('Undo the closing?'),
          message: t('The settlement balance of this closing will be removed.'),
          confirmLabel: t('Undo closing'),
          danger: true,
        });
        if (!confirmed) return false;
        input.confirm_undo = true;
      }
      return editingDebt
        ? invoke('update_debt', { debtId: editingDebt.id, input, owners: ownersBlock.read(), ...box3Field.args() })
        : invoke('create_debt', { input, owners: ownersBlock.read(), ...box3Field.args() });
    },
  });
}

function deleteDebt(debt) {
  return deleteWithConfirm({
    title: t('Delete {name}?', { name: debt.name }),
    message: t('This debt and all its balances will be deleted.'),
    confirmLabel: t('Delete debt'),
    command: 'delete_debt',
    args: { debtId: debt.id },
    changed,
  });
}

// ---- Statement dialog ----

const statementForm = createRecordForm({
  form: 'debt-statement-form',
  dialog: 'debt-statement-dialog',
  title: 'debt-statement-dialog-title',
  error: 'debt-statement-error',
  periodLabel: 'debt-statement-period-label',
  copy: 'debt-statement-copy',
  parentField: 'debt_id',
  parents: () => debts,
  valueFields: ['balance', 'note'],
  focusField: 'balance',
  titleText: (statement) => (statement ? t('Edit balance {period}', { period: statement.period }) : t('Add balance')),
});

function submitStatement() {
  const form = $('debt-statement-form');
  const args = {
    debtId: form.elements.debt_id.value,
    period: form.elements.period.value,
    balance: form.elements.balance.value,
    note: form.elements.note.value,
  };
  const editing = statementForm.editing;
  return saveDialog({
    dialog: 'debt-statement-dialog',
    error: 'debt-statement-error',
    changed,
    save: () =>
      editing
        ? // The statement is found by its current period; the field holds the new one (CSD-011 REQ-12).
          invoke('update_debt_statement', { ...args, period: editing.period, newPeriod: args.period })
        : invoke('add_debt_statement', args),
  });
}

/** Fills the balance from the latest statement of the debt chosen in the form (CSD-011 REQ-15). */
async function copyPrevious() {
  const form = $('debt-statement-form');
  try {
    const prefill = await invoke('copy_previous_debt_statement', { debtId: form.elements.debt_id.value });
    form.elements.balance.value = amountForInput(prefill.balance);
    form.elements.note.value = '';
  } catch (error) {
    showError('debt-statement-error', error);
  }
}

function deleteStatement(statement) {
  return deleteWithConfirm({
    title: t('Delete the balance of {period}?', { period: statement.period }),
    message: t('The balance of {period} of {name} and its note will be deleted.', { period: statement.period, name: statement.debt_name }),
    confirmLabel: t('Delete balance'),
    command: 'delete_debt_statement',
    args: { debtId: statement.debt_id, period: statement.period },
    changed,
  });
}

export function initDebtsOverview({ onChanged: callback }) {
  onChanged = callback;
  activeOnly = initActiveOnly({ button: 'debt-active-only', list: 'debt-list', note: 'debt-none-active' });
  // The quick search shows a row that the button hides (CSD-039 REQ-11).
  onReveal('debt', () => activeOnly.off());
  $('debt-add').addEventListener('click', () => openDebtDialog(null));
  $('debt-add-first').addEventListener('click', () => openDebtDialog(null));
  submitOnce($('debt-form'), submitDebt);
  $('debt-form').elements.category.addEventListener('change', () => {
    applyCategory();
    followHouse();
  });
  $('debt-form').elements.house_id.addEventListener('change', followHouse);
  $('debt-statement-add').addEventListener('click', () => {
    statementForm.open();
    // On the page of one item the dialog starts on it.
    const item = openItemId('debts');
    if (item === null) return;
    $('debt-statement-form').elements.debt_id.value = item;
    statementForm.apply({ resetPeriod: true });
  });
  initViews('debts', {
    landing: ['debts', 'totals', 'statements'],
    compact: ['totals', 'statements'],
    views: { totals: ['totals'], statements: ['statements'] },
    item: { list: 'debt-list', records: 'statements', filter: statementsFilter },
  });
  $('debt-statement-copy').addEventListener('click', copyPrevious);
  submitOnce($('debt-statement-form'), submitStatement);
  $('debt-statement-form').elements.debt_id.addEventListener('change', () => statementForm.apply({ resetPeriod: true }));
}

// A filter that hides the record is cleared when the quick search jumps to it (CSD-039 REQ-11).
onReveal('debt_statement', () => statementsFilter.reset());
