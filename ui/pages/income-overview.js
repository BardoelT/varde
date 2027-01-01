// Employment income: jobs, yearly totals over all jobs, and the paychecks and annual statements of all jobs (CSD-001).
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showError, showToast, setHint, submitOnce } from '../shared/dom.js';
import { amountForInput, formatAmount, formatLabel, formatDate, currentYear, currentMonth } from '../shared/format.js';
import { t } from '../shared/i18n.js';
import { createStatementFilter, renderFilteredTable } from '../shared/statement-filter.js';
import { openDialog, saveDialog, deleteWithConfirm } from '../shared/crud.js';
import { accountRow, numCell, recordActions, rowHeader, toggleEmpty, showFigures } from '../shared/list-rows.js';
import { onReveal, revealKey } from '../shared/reveal.js';
import { initViews, openItemId } from '../shared/views.js';
import { createPersonField, loadOwners, shareTag } from '../shared/owners.js';
import { adults, selectedPerson } from '../shared/people.js';

let jobs = [];
/** The pension savings shown under the person filter, without the table filter (CSD-040). */
let savings = [];
/** The rows of "Yearly totals" as Rust sent them. */
let totalRows = [];
/** Which years the user opened or closed; the others follow the current year (CSD-040 REQ-9). */
const openYears = new Map();
/** The owner of each job by job id, loaded with the list (CSD-041 REQ-9, REQ-10). */
let ownersById = {};
const personField = createPersonField('job-person-field', 'job-owner');
let onChanged = async () => {};

function jobDates(job) {
  return `${formatDate(job.start_date)} – ${job.end_date ? formatDate(job.end_date) : t('present')}`;
}

/** The pay period as Rust names it, in the chosen language. */
function payPeriodName(payPeriod) {
  return payPeriod === 'Yearly' ? t('Yearly') : t('Monthly');
}

function jobMeta(job) {
  return [job.title, jobDates(job), payPeriodName(job.period)].filter(Boolean).join(' · ');
}

const amountCell = (value) => numCell(formatAmount(value));

// ---- Rendering ----

function renderJobs() {
  const hasContent = jobs.length > 0 || savings.length > 0;
  toggleEmpty('income-empty', 'income-content', hasContent);
  $('job-add').hidden = !hasContent;
  $('job-list').replaceChildren(
    ...jobs.map((job) =>
      accountRow({
        name: job.employer,
        item: job.id,
        reveal: revealKey('job', job.id),
        meta: jobMeta(job),
        tag: shareTag(ownersById[job.id]),
        note: job.note,
        edit: { label: t('Edit {name}', { name: job.employer }), onClick: () => openJobDialog(job) },
        remove: { label: t('Delete {name}', { name: job.employer }), onClick: () => deleteJob(job) },
      }),
    ),
  );
}

const isOpen = (row) => openYears.get(row.totals?.year ?? row.year) ?? row.current;

const roomText = (row) => (row.room_amount === null ? '' : t('{amount} at {rate}%', { amount: formatAmount(row.room_amount), rate: formatLabel(row.room_rate) }));

/** The cells of a year or of one adult in it. A household row has an empty room (CSD-040 REQ-9). */
function totalCells(row, taxShown, household) {
  const cells = [amountCell(row.total_gross), amountCell(row.pension_saved), amountCell(row.after_pension)];
  if (!taxShown) return cells;
  if (row.tax_saved == null) return [...cells, numCell('—'), numCell('—')];
  return [...cells, amountCell(row.tax_saved), numCell(household ? '' : roomText(row))];
}

function yearRows(row, index) {
  const household = (row.people?.length ?? 0) > 0;
  const open = household && isOpen(row);
  const year = String(row.year);
  const label = household
    ? h(
        'button',
        {
          type: 'button',
          class: 'row-toggle',
          'aria-expanded': String(open),
          onClick: () => {
            openYears.set(row.year, !open);
            renderTotals(totalRows);
            $('totals-rows').querySelector(`[data-year="${year}"] .row-toggle`)?.focus();
          },
        },
        h('span', { class: 'year-chevron', 'aria-hidden': 'true' }),
        year,
      )
    : year;
  const older = index >= 5 ? ' older' : '';
  const main = h('tr', { 'data-year': year, class: (household ? 'year-row' : 'year-row-plain') + older }, rowHeader(label), ...totalCells(row, row.tax_shown, household));
  // As on the Transactions page, the whole year line opens and closes it; the button is the keyboard way in.
  if (household) main.addEventListener('click', (event) => event.target.closest('button') || main.querySelector('.row-toggle').click());
  if (!open) return [main];
  return [main, ...row.people.map((person) => h('tr', { class: 'person-row' + older }, rowHeader(person.name), ...totalCells(person, row.tax_shown, false)))];
}

function renderTotals(totals) {
  totalRows = totals;
  const hasRows = totals.length > 0;
  $('totals-empty').hidden = hasRows;
  $('totals-table').hidden = !hasRows;
  $('totals-note').hidden = !hasRows;
  const taxShown = totals.every((row) => row.tax_shown);
  for (const cell of $('totals-table').querySelectorAll('.tax-col')) cell.hidden = !taxShown;
  $('totals-rows').replaceChildren(...totals.flatMap(yearRows));
}

/** The headline figures of the landing page: the newest year, as Rust added it up. */
function renderFigures([newest]) {
  showFigures(
    'income-figures',
    newest
      ? [
          [t('Total gross in {year}', { year: newest.year }), formatAmount(newest.total_gross)],
          [t('Pension saved'), formatAmount(newest.pension_saved)],
          ...(newest.tax_shown && newest.room_amount ? [[t('Room in top bracket'), formatAmount(newest.room_amount)]] : []),
        ]
      : [],
  );
}

// ---- What-if (CSD-040 REQ-10) ----

/** Only the answer to the latest question is shown. */
let asked = 0;

function renderWhatIf() {
  const years = totalRows.filter((row) => row.tax_saved != null);
  const people = adults().filter((person) => selectedPerson() === null || person.id === selectedPerson());
  $('what-if').hidden = years.length === 0 || people.length === 0;
  const yearSelect = $('what-if-year');
  const personSelect = $('what-if-person');
  const chosenYear = yearSelect.value;
  const chosenPerson = personSelect.value;
  yearSelect.replaceChildren(...years.map((row) => h('option', { value: String(row.year) }, String(row.year))));
  const kept = years.find((row) => String(row.year) === chosenYear) ?? years.find((row) => row.current) ?? years[0];
  yearSelect.value = kept ? String(kept.year) : '';
  personSelect.replaceChildren(...people.map((person) => h('option', { value: person.id }, person.name)));
  personSelect.value = people.some((person) => person.id === chosenPerson) ? chosenPerson : (people[0]?.id ?? '');
  $('what-if-person-field').hidden = people.length < 2;
  askWhatIf();
}

async function askWhatIf() {
  asked += 1;
  const question = asked;
  const result = $('what-if-result');
  const amount = $('what-if-amount').value;
  // Nothing is asked until there is a digit other than 0.
  if ($('what-if').hidden || !/[1-9]/.test(amount)) {
    result.textContent = '';
    return;
  }
  let text;
  try {
    const answer = await invoke('pension_what_if', { year: Number($('what-if-year').value), personId: $('what-if-person').value, amount });
    text = t('This saves {saves} in tax and costs you {costs}.', { saves: formatAmount(answer.saves), costs: formatAmount(answer.costs) });
  } catch (error) {
    text = errorText(error);
  }
  if (question === asked) result.textContent = text;
}

const entriesFilter = createStatementFilter({
  periodHost: 'paycheck-period-filter',
  entityHost: 'paycheck-entity-filter',
  entityTitle: 'Job',
  entities: () => jobs.filter((job) => job.entry_count > 0).map((job) => ({ id: job.id, label: job.employer })),
  onChange: () => reloadEntries().catch((error) => showToast(errorText(error))),
});

/** Loads the rows through the filter and shows them (CSD-028). */
async function reloadEntries() {
  showEntries(await loadEntries());
}

/** Paychecks, statements and pension savings through the same filter, newest first (CSD-040 REQ-14). */
async function loadEntries() {
  const count = (rows) => rows.length;
  const [entries, pension] = await Promise.all([entriesFilter.load('list_entries', count), entriesFilter.load('list_pension_savings', count)]);
  // "2026" counts as December of that year, a day as that day of its month.
  const order = (row) => (row.date ?? (row.period.length === 4 ? `${row.period}-12` : row.period)).slice(0, 7);
  const result = [...entries.result, ...pension.result].sort((a, b) => order(b).localeCompare(order(a)));
  return { result, hasData: entries.hasData || pension.hasData };
}

function showEntries({ result, hasData }) {
  entriesFilter.show(hasData);
  renderEntries(result, hasData);
}

function renderEntries(entries, hasData) {
  renderFilteredTable({ empty: 'paycheck-empty', nomatch: 'paycheck-nomatch', table: 'paycheck-table', body: 'paycheck-rows' }, { rows: entries, hasData }, (e) => (e.date ? savingRow(e) : salaryRow(e)));
}

function savingRow(saving) {
  const date = formatDate(saving.date);
  const label = `${saving.name} ${date}`;
  return h(
    'tr',
    {},
    rowHeader(date),
    h('td', { class: 'wrap' }, `${saving.name} · ${t('Pension saving')}`),
    h('td', { class: 'num', colspan: '4' }, formatAmount(saving.amount)),
    recordActions({
      edit: { label: t('Edit {name}', { name: label }), onClick: () => openEntryDialog(saving) },
      remove: { label: t('Delete {name}', { name: label }), onClick: () => deleteSaving(saving) },
    }),
  );
}

function salaryRow(e) {
  return h(
    'tr',
    { 'data-reveal': revealKey('paycheck', `${e.job_id}|${e.period}`) },
    rowHeader(e.period),
    h('td', { class: 'wrap' }, e.employer),
    amountCell(e.gross_salary),
    amountCell(e.holiday_pay),
    amountCell(e.bonus),
    amountCell(e.total_gross),
    recordActions({
      edit: { label: t('Edit {name} {period}', { name: e.employer, period: e.period }), onClick: () => openEntryDialog(e) },
      remove: { label: t('Delete {name} {period}', { name: e.employer, period: e.period }), onClick: () => deleteEntry(e) },
    }),
  );
}

/** Reloads everything from Rust. */
export async function reloadIncomeOverview() {
  const [list, owners, saved] = await Promise.all([invoke('list_jobs'), loadOwners('job'), invoke('list_pension_savings')]);
  jobs = list;
  ownersById = owners;
  savings = saved;
  renderJobs();
  if (jobs.length === 0 && savings.length === 0) {
    entriesFilter.show(false);
    return;
  }
  const [totals, loaded] = await Promise.all([invoke('yearly_totals'), loadEntries()]);
  renderFigures(totals);
  renderTotals(totals);
  renderWhatIf();
  showEntries(loaded);
}

async function changed() {
  await reloadIncomeOverview();
  await onChanged();
}

// ---- Job dialog ----

let editingJob = null;

function openJobDialog(job) {
  editingJob = job;
  openDialog({
    dialog: 'job-dialog',
    form: 'job-form',
    error: 'job-error',
    title: 'job-dialog-title',
    titleText: job ? t('Edit job') : t('Add job'),
    focus: 'employer',
    fill(form) {
      // The pay period is locked once the job has entries (CSD-001 REQ-24).
      const locked = Boolean(job && job.entry_count > 0);
      form.elements.period.disabled = locked;
      setHint('job-period-hint', locked);
      if (job) {
        form.elements.period.value = job.period;
        form.elements.note.value = job.note ?? '';
        form.elements.employer.value = job.employer;
        form.elements.title.value = job.title ?? '';
        form.elements.start_date.value = formatDate(job.start_date);
        form.elements.end_date.value = job.end_date ? formatDate(job.end_date) : '';
      }
      personField.fill(job ? ownersById[job.id] : null);
    },
  });
}

function submitJob() {
  const form = $('job-form');
  const input = {
    employer: form.elements.employer.value,
    title: form.elements.title.value,
    start_date: form.elements.start_date.value,
    end_date: form.elements.end_date.value,
    note: form.elements.note.value,
  };
  if (!form.elements.period.disabled) input.period = form.elements.period.value;
  return saveDialog({
    dialog: 'job-dialog',
    error: 'job-error',
    changed,
    save: () =>
      editingJob
        ? invoke('update_job', { jobId: editingJob.id, input, owners: personField.read() })
        : invoke('create_job', { input, owners: personField.read() }),
  });
}

function deleteJob(job) {
  return deleteWithConfirm({
    title: t('Delete {name}?', { name: job.employer }),
    message: t('This job and all its paychecks and statements will be deleted.'),
    confirmLabel: t('Delete job'),
    command: 'delete_job',
    args: { jobId: job.id },
    changed,
  });
}

// ---- Entry dialog: a paycheck for a monthly job, an annual statement for a yearly job ----

let editingEntry = null;
/** Whether the form currently asks for a year, so the period resets only when it changes. */
let formIsYearly = false;

function fillJobChoices(selectedId) {
  // The list is in job order, so the first option is the newest job (CSD-001 AC-5.6).
  const select = $('paycheck-form').elements.job_id;
  select.replaceChildren(
    ...jobs.map((job) => h('option', { value: job.id }, t('{employer} · from {date}', { employer: job.employer, date: formatDate(job.start_date) }))),
  );
  select.value = selectedId ?? jobs[0]?.id ?? '';
}

function chosenJob() {
  return jobs.find((job) => job.id === $('paycheck-form').elements.job_id.value);
}

/** Titles and asks for a month or a year, following the chosen job (CSD-001 REQ-28). */
function applyPayPeriod({ resetPeriod }) {
  const form = $('paycheck-form');
  const yearly = chosenJob()?.period === 'Yearly';
  $('paycheck-dialog-title').textContent = yearly ? t('Add annual statement') : t('Add paycheck');
  $('paycheck-period-label').textContent = yearly ? t('Year') : t('Month');
  form.elements.period.placeholder = yearly ? String(new Date().getFullYear() - 1) : 'yyyy-mm';
  form.elements.period.maxLength = yearly ? 4 : 7;
  $('paycheck-copy').textContent = yearly ? t('Copy previous year') : t('Copy previous month');
  if (resetPeriod && yearly !== formIsYearly) {
    form.elements.period.value = yearly ? currentYear() : currentMonth();
  }
  formIsYearly = yearly;
}

/** Shows the fields of the chosen type of entry (CSD-040 REQ-1). */
function applyType() {
  const pension = $('entry-type').value === 'pension';
  $('entry-salary').hidden = pension;
  $('entry-pension').hidden = !pension;
  $('entry-save').textContent = pension ? t('Save pension saving') : t('Save paycheck');
  if (pension) {
    const editing = Boolean(editingEntry);
    $('paycheck-dialog-title').textContent = editing ? t('Edit pension saving') : t('Add pension saving');
  } else if (!editingEntry) {
    applyPayPeriod({ resetPeriod: false });
  }
}

function fillSaving(saving) {
  const form = $('paycheck-form');
  const people = adults();
  form.elements.saving_person.replaceChildren(...people.map((person) => h('option', { value: person.id }, person.name)));
  form.elements.saving_person.value = saving?.person ?? selectedPerson() ?? people[0]?.id ?? '';
  if (!form.elements.saving_person.value) form.elements.saving_person.value = people[0]?.id ?? '';
  $('saving-person-field').hidden = people.length < 2;
  if (!saving) return;
  form.elements.saving_date.value = formatDate(saving.date);
  form.elements.saving_amount.value = amountForInput(saving.amount);
  form.elements.saving_note.value = saving.note;
}

/** Opens the form to add an entry, or to edit `entry` when given. */
function openEntryDialog(entry = null) {
  editingEntry = entry;
  const form = $('paycheck-form');
  form.reset();
  $('paycheck-error').hidden = true;
  const saving = Boolean(entry?.date);
  // Without a job there is only a pension saving to add; an entry keeps its type.
  $('entry-type-field').hidden = Boolean(entry) || jobs.length === 0;
  $('entry-type').value = saving || jobs.length === 0 ? 'pension' : 'salary';
  fillSaving(saving ? entry : null);
  if (saving) {
    applyType();
    $('paycheck-dialog').showModal();
    form.elements.saving_amount.focus();
    return;
  }
  fillJobChoices(entry?.job_id);
  form.elements.job_id.disabled = Boolean(entry);
  $('paycheck-copy').hidden = Boolean(entry);
  if (entry) {
    const statement = entry.kind === 'statement';
    $('paycheck-dialog-title').textContent = statement
      ? t('Edit annual statement {period}', { period: entry.period })
      : t('Edit paycheck {period}', { period: entry.period });
    $('paycheck-period-label').textContent = statement ? t('Year') : t('Month');
    form.elements.period.maxLength = statement ? 4 : 7;
    form.elements.period.value = entry.period;
    form.elements.gross_salary.value = amountForInput(entry.gross_salary);
    form.elements.holiday_pay.value = amountForInput(entry.holiday_pay);
    form.elements.bonus.value = amountForInput(entry.bonus);
  } else {
    formIsYearly = null; // force the period to its default for the first job
    form.elements.period.value = '';
    if (jobs.length > 0) applyPayPeriod({ resetPeriod: true });
  }
  applyType();
  $('paycheck-dialog').showModal();
  const first = $('entry-type').value === 'pension' ? form.elements.saving_date : entry ? form.elements.gross_salary : form.elements.period;
  first.focus();
}

function submitEntry() {
  const form = $('paycheck-form');
  const amounts = {
    gross_salary: form.elements.gross_salary.value,
    holiday_pay: form.elements.holiday_pay.value,
    bonus: form.elements.bonus.value,
  };
  const editing = editingEntry;
  return saveDialog({
    dialog: 'paycheck-dialog',
    error: 'paycheck-error',
    changed,
    save() {
      if ($('entry-type').value === 'pension') {
        const input = {
          person_id: form.elements.saving_person.value,
          date: form.elements.saving_date.value,
          amount: form.elements.saving_amount.value,
          note: form.elements.saving_note.value,
        };
        return editing ? invoke('update_pension_saving', { savingId: editing.id, input }) : invoke('add_pension_saving', { input });
      }
      if (editing) {
        // The entry is found by its current month or year; the field holds the new one (CSD-001 REQ-29).
        const { job_id: jobId, period } = editing;
        const newPeriod = form.elements.period.value;
        return editing.kind === 'statement'
          ? invoke('update_statement', { jobId, year: period, newYear: newPeriod, amounts })
          : invoke('update_paycheck', { jobId, month: period, newMonth: newPeriod, amounts });
      }
      const jobId = form.elements.job_id.value;
      const period = form.elements.period.value;
      return chosenJob()?.period === 'Yearly'
        ? invoke('add_statement', { jobId, year: period, amounts })
        : invoke('add_paycheck', { jobId, month: period, amounts });
    },
  });
}

/** Fills the form from the latest entry of the job chosen in it (CSD-001 REQ-9). */
async function copyPrevious() {
  const form = $('paycheck-form');
  try {
    const prefill = await invoke('copy_previous_entry', { jobId: form.elements.job_id.value });
    form.elements.gross_salary.value = amountForInput(prefill.gross_salary);
    form.elements.holiday_pay.value = amountForInput(prefill.holiday_pay);
    form.elements.bonus.value = amountForInput(prefill.bonus);
  } catch (error) {
    showError('paycheck-error', error);
  }
}

function deleteEntry(entry) {
  const statement = entry.kind === 'statement';
  const values = { period: entry.period, employer: entry.employer };
  return deleteWithConfirm({
    title: t(statement ? 'Delete the annual statement of {period}?' : 'Delete the paycheck of {period}?', values),
    message: t(
      statement
        ? 'The annual statement of {period} of {employer} will be deleted.'
        : 'The paycheck of {period} of {employer} will be deleted.',
      values,
    ),
    confirmLabel: t(statement ? 'Delete annual statement' : 'Delete paycheck'),
    command: statement ? 'delete_statement' : 'delete_paycheck',
    args: statement ? { jobId: entry.job_id, year: entry.period } : { jobId: entry.job_id, month: entry.period },
    changed,
  });
}

function deleteSaving(saving) {
  const values = { date: formatDate(saving.date), name: saving.name };
  return deleteWithConfirm({
    title: t('Delete the pension saving of {date}?', values),
    message: t('The pension saving of {date} of {name} will be deleted.', values),
    confirmLabel: t('Delete pension saving'),
    command: 'delete_pension_saving',
    args: { savingId: saving.id },
    changed,
  });
}

export function initIncomeOverview({ onChanged: callback }) {
  onChanged = callback;
  $('job-add').addEventListener('click', () => openJobDialog(null));
  $('job-add-first').addEventListener('click', () => openJobDialog(null));
  submitOnce($('job-form'), submitJob);
  $('paycheck-add').addEventListener('click', () => {
    openEntryDialog();
    // On the page of one job the dialog starts on it.
    const item = openItemId('income');
    if (item === null) return;
    $('paycheck-form').elements.job_id.value = item;
    applyPayPeriod({ resetPeriod: true });
  });
  initViews('income', {
    landing: ['jobs', 'totals', 'paychecks'],
    compact: ['totals', 'paychecks'],
    views: { totals: ['totals'], paychecks: ['paychecks'] },
    item: { list: 'job-list', records: 'paychecks', filter: entriesFilter },
  });
  $('entry-type').addEventListener('change', applyType);
  $('what-if').addEventListener('submit', (event) => event.preventDefault());
  $('what-if-amount').addEventListener('input', askWhatIf);
  $('what-if-person').addEventListener('change', askWhatIf);
  $('what-if-year').addEventListener('change', askWhatIf);
  $('paycheck-copy').addEventListener('click', copyPrevious);
  submitOnce($('paycheck-form'), submitEntry);
  $('paycheck-form').elements.job_id.addEventListener('change', () => applyPayPeriod({ resetPeriod: true }));
}

// A filter that hides the record is cleared when the quick search jumps to it (CSD-039 REQ-11).
onReveal('paycheck', () => entriesFilter.reset());
