// Update (CSD-042): the figures of one month or of one year on one page. It lists what gets a figure, shows
// what is already saved and saves what was typed, with the same commands as the page of each area. It
// computes no figure: amounts go to Rust as typed.
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showToast, submitOnce, reloadAfterSave } from '../shared/dom.js';
import { amountForInput, currentMonth, currentYear, formatAmount, formatDate } from '../shared/format.js';
import { t, tn } from '../shared/i18n.js';

const MONTH = /^\d{4}-(0[1-9]|1[0-2])$/;
const YEAR = /^(19|2\d)\d{2}$/;

const monthly = (item) => item.period === 'Monthly';
/** Today as an ISO date in local time. */
const today = () => `${currentMonth()}-${String(new Date().getDate()).padStart(2, '0')}`;
/** The year of a month, a year or an ISO date. */
const yearOf = (text) => text.slice(0, 4);
const yearBefore = (year) => String(Number(year) - 1);

/** The newest of the records in a year; periods and ISO dates compare as text. */
const newestIn = (records, year, at = 'period') =>
  records.filter((record) => yearOf(record[at]) === year).sort((a, b) => b[at].localeCompare(a[at]))[0];
/** A record as what "Last" says and "Same as last" fills in. */
const lastOf = (record, amount, at = 'period') => (record ? { amount: record[amount], period: record[at] } : null);

/**
 * The areas of accounts, houses and debts. `inYear` says whether a thing existed in a year, `wanted`
 * whether it gets a figure for a month, and `previous` what "Same as last" fills in.
 */
const series = ({ key, title, list, listKey, entries, idKey, idArg, latest, latestKey, fields, wanted, inYear = () => true, add, update }) => {
  async function read() {
    const [overview, records] = await Promise.all([invoke(list, { person: null }), invoke(entries, { person: null })]);
    return { things: overview[listKey], records };
  }
  const row = (thing, period, record, last) => ({ id: thing.id, name: thing.name, period, record, last });
  return {
    key,
    title,
    fields,
    async month(month) {
      const { things, records } = await read();
      return things.filter((thing) => monthly(thing) && wanted(thing)).map((thing) =>
        row(
          thing,
          month,
          records.find((record) => record[idKey] === thing.id && record.period === month),
          thing[latestKey] === null ? null : { amount: thing[latestKey], period: thing.latest_period },
        ));
    },
    /**
     * Every thing of the year, with its newest figure in it and, as "Last", its newest of the year before.
     * A monthly thing is saved as December. The opening of a debt is not a figure of its own.
     */
    async year(year) {
      const { things, records } = await read();
      return things.filter((thing) => inYear(thing, year)).map((thing) => {
        const own = records.filter((record) => record[idKey] === thing.id && !record.opening);
        return row(
          thing,
          monthly(thing) ? `${year}-12` : year,
          newestIn(own, year),
          lastOf(newestIn(own, yearBefore(year)), latest),
        );
      });
    },
    async previous(item) {
      return { [latest]: amountForInput(item.last.amount) };
    },
    save: (item, values) =>
      item.record?.period === item.period
        ? invoke(update, { [idArg]: item.id, period: item.period, newPeriod: item.period, note: item.record.note, ...values })
        : invoke(add, { [idArg]: item.id, period: item.period, note: '', ...values }),
  };
};

const PAY_FIELDS = [
  { name: 'gross_salary', arg: 'gross_salary', label: 'Gross salary' },
  { name: 'holiday_pay', arg: 'holiday_pay', label: 'Holiday pay' },
  { name: 'bonus', arg: 'bonus', label: 'Bonus' },
];

/** The jobs that get a paycheck for a month, or an annual statement for a year. */
const income = {
  key: 'income',
  title: 'Income',
  fields: PAY_FIELDS,
  async rows(kind, period, held, lastRecord) {
    const [jobs, records] = await Promise.all([invoke('list_jobs', { person: null }), invoke('list_entries', { person: null })]);
    const entries = records.filter((record) => record.kind === kind);
    return jobs.filter(held).map((job) => {
      const own = entries.filter((record) => record.job_id === job.id);
      return {
        id: job.id,
        name: job.employer,
        period,
        record: own.find((record) => record.period === period),
        last: lastOf(lastRecord(own), 'gross_salary'),
        lastRecord: lastRecord(own),
      };
    });
  },
  // A job counts for a month or a year it was held in; ISO dates, months and years compare as text.
  month(month) {
    return this.rows('paycheck', month, (job) => monthly(job) && job.start_date.slice(0, 7) <= month && (job.end_date === null || job.end_date.slice(0, 7) >= month), (own) => own[0]);
  },
  year(year) {
    return this.rows('statement', year, (job) => !monthly(job) && yearOf(job.start_date) <= year && (job.end_date === null || yearOf(job.end_date) >= year), (own) => newestIn(own, yearBefore(year)));
  },
  async previous(item) {
    // A year copies the statement of the year before; a month what Rust prefills.
    const prefill = item.period.length === 4 ? item.lastRecord : await invoke('copy_previous_entry', { jobId: item.id });
    return Object.fromEntries(PAY_FIELDS.map(({ name }) => [name, amountForInput(prefill[name])]));
  },
  save(item, values) {
    const yearly = item.period.length === 4;
    if (!item.record) {
      return yearly
        ? invoke('add_statement', { jobId: item.id, year: item.period, amounts: values })
        : invoke('add_paycheck', { jobId: item.id, month: item.period, amounts: values });
    }
    return yearly
      ? invoke('update_statement', { jobId: item.id, year: item.period, newYear: item.period, amounts: values })
      : invoke('update_paycheck', { jobId: item.id, month: item.period, newMonth: item.period, amounts: values });
  },
};

/**
 * The pension savings of a year: a field per saving of an adult, those still to come included, and for an
 * adult without one a field that is saved as of 31 December.
 */
const pension = {
  key: 'pension',
  title: 'Pension saving',
  fields: [{ name: 'amount', arg: 'amount', label: 'Amount' }],
  async month() {
    return [];
  },
  async year(year) {
    const [household, savings] = await Promise.all([invoke('get_household'), invoke('list_pension_savings', { person: null })]);
    return household.people
      .filter((person) => person.role === 'adult')
      .flatMap((person) => {
        const own = savings.filter((saving) => saving.person === person.id);
        const before = newestIn(own, yearBefore(year), 'date');
        const last = before ? { amount: before.amount, period: yearBefore(year) } : null;
        const inYear = own.filter((saving) => yearOf(saving.date) === year).sort((a, b) => a.date.localeCompare(b.date));
        return (inYear.length > 0 ? inYear : [undefined]).map((record) => ({
          id: record?.id ?? person.id, person: person.id, name: person.name, period: year, record, last,
        }));
      });
  },
  async previous(item) {
    return { amount: amountForInput(item.last.amount) };
  },
  save(item, values) {
    const date = item.record ? formatDate(item.record.date) : `31/12/${item.period}`;
    const input = { person_id: item.person, date, amount: values.amount, note: item.record?.note ?? '' };
    return item.record ? invoke('update_pension_saving', { savingId: item.record.id, input }) : invoke('add_pension_saving', { input });
  },
};

const AREAS = [
  series({
    key: 'bank', title: 'Bank accounts', list: 'list_bank_accounts', listKey: 'accounts', entries: 'list_bank_entries',
    idKey: 'account_id', idArg: 'accountId', latest: 'balance', latestKey: 'latest_balance',
    fields: [{ name: 'balance', arg: 'balance', label: 'Balance' }],
    wanted: () => true, add: 'add_bank_entry', update: 'update_bank_entry',
  }),
  series({
    key: 'investments', title: 'Investments', list: 'list_investment_accounts', listKey: 'accounts', entries: 'list_investment_statements',
    idKey: 'account_id', idArg: 'accountId', latest: 'balance', latestKey: 'latest_balance',
    fields: [{ name: 'balance', arg: 'balance', label: 'Balance' }, { name: 'net_deposits', arg: 'netDeposits', label: 'Net deposits' }],
    wanted: () => true, add: 'add_investment_statement', update: 'update_investment_statement',
  }),
  series({
    key: 'houses', title: 'Houses', list: 'list_houses', listKey: 'houses', entries: 'list_house_valuations',
    idKey: 'house_id', idArg: 'houseId', latest: 'value', latestKey: 'latest_value',
    fields: [{ name: 'value', arg: 'value', label: 'Value' }],
    wanted: (house) => house.held,
    inYear: (house, year) => yearOf(house.purchase_date) <= year && (!house.sell_date || yearOf(house.sell_date) >= year),
    add: 'add_house_valuation', update: 'update_house_valuation',
  }),
  series({
    key: 'debts', title: 'Debts', list: 'list_debts', listKey: 'debts', entries: 'list_debt_statements',
    idKey: 'debt_id', idArg: 'debtId', latest: 'balance', latestKey: 'latest_balance',
    fields: [{ name: 'balance', arg: 'balance', label: 'Balance' }],
    wanted: (debt) => !debt.repaid,
    // A repaid debt counts up to the year it was settled, or of its last figure.
    inYear: (debt, year) => {
      const ended = debt.settlement?.date ?? (debt.repaid ? debt.latest_period : null);
      return (!debt.opening_date || yearOf(debt.opening_date) <= year) && (!ended || yearOf(ended) >= year);
    },
    add: 'add_debt_statement', update: 'update_debt_statement',
  }),
  income,
  pension,
];

/** `month` or `year`. */
let mode = 'month';
/** What was typed and not saved yet, by row, so a redraw keeps it. */
const drafts = new Map();
/** The message of the last failed save, by row. */
const failures = new Map();
/** The rows drawn now. */
let rows = [];
let onChanged = async () => {};
let request = 0;

const chosen = () => $(mode === 'year' ? 'update-year' : 'update-month').value;
const isChosenValid = () => (mode === 'year' ? YEAR : MONTH).test(chosen());
const isOpen = () => $('update').classList.contains('active');

/**
 * The values a row starts with: those saved, else empty. Net deposits belong to their own period, so a
 * figure of an earlier month does not carry them to December.
 */
const startValues = (area, record, period) => {
  const carried = (name) => record && (name !== 'net_deposits' || record.period === period);
  return Object.fromEntries(area.fields.map((field) => [field.name, carried(field.name) ? amountForInput(record[field.name]) : '']));
};

function buildRow(area, item) {
  const { record } = item;
  const key = `${area.key}|${item.id}|${item.period}`;
  const start = startValues(area, record, item.period);
  const values = drafts.get(key) ?? start;
  // The first balance of a debt and a settlement come from the debt itself and are not edited here.
  const locked = Boolean(record?.locked);
  const row = { area, item, key, start, inputs: {} };
  const inputs = area.fields.map((field) => {
    const input = h('input', {
      type: 'text', inputmode: 'decimal', autocomplete: 'off', class: 'update-input', placeholder: '0.00',
      'aria-label': `${item.name}: ${t(field.label)}`, readonly: locked,
    });
    input.value = values[field.name];
    input.addEventListener('input', () => drafts.set(key, typed(row)));
    row.inputs[field.name] = input;
    return h('label', { class: 'field update-field' }, h('span', {}, t(field.label)), input);
  });
  const none = mode === 'year' ? t('No figures in {period}', { period: yearBefore(chosen()) }) : t('No figures yet');
  const last = item.last ? t('Last: {amount} ({period})', { amount: formatAmount(item.last.amount), period: item.last.period }) : none;
  // In the year view a monthly thing shows the month its figure is from, or is saved as.
  let note = '';
  // A pension saving says its day; one after today is scheduled.
  const scheduled = Boolean(record?.date) && record.date > today();
  if (record?.date) {
    note = ` · ${t(scheduled ? 'Scheduled for {date}' : 'Saved on {date}', { date: formatDate(record.date) })}`;
  } else if (mode === 'year' && item.period !== chosen()) {
    note = record && record.period !== item.period
      ? ` · ${t('From {period}', { period: record.period })}`
      : ` · ${t('Saved as {period}', { period: item.period })}`;
  }
  const copy = h('button', { type: 'button', class: 'btn update-copy', disabled: !item.last || locked }, t('Same as last'));
  copy.addEventListener('click', async () => {
    try {
      const prefill = await area.previous(item);
      for (const [name, value] of Object.entries(prefill)) row.inputs[name].value = value;
      drafts.set(key, typed(row));
    } catch (error) {
      showToast(errorText(error));
    }
  });
  rows.push(row);
  return h(
    'li',
    { class: 'update-row', 'data-key': key },
    h('div', { class: 'update-name' }, h('span', { class: 'job-name' }, item.name), h('span', { class: 'job-meta' }, `${last}${note}`)),
    ...inputs,
    copy,
    h('span', { class: 'update-mark' }, record ? h('span', { class: 'badge update-saved' }, t(scheduled ? 'Scheduled' : 'Saved')) : null),
    failures.has(key) ? h('p', { class: 'form-error update-error', role: 'alert' }, failures.get(key)) : null,
  );
}

const typed = (row) => Object.fromEntries(Object.entries(row.inputs).map(([name, input]) => [name, input.value]));

/** The switch, the period field and the save button of the mode. A year that is not over is saved as a draft. */
function showMode() {
  const year = mode === 'year';
  $('update-mode-month').setAttribute('aria-pressed', String(!year));
  $('update-mode-year').setAttribute('aria-pressed', String(year));
  $('update-month-field').hidden = year;
  $('update-year-field').hidden = !year;
  $('update-save').textContent = year && $('update-year').value >= currentYear() ? t('Save draft') : t('Save all');
}

/** Loads the figures of the month or year and draws the page. */
async function reloadUpdate() {
  const mine = ++request;
  showMode();
  if (!isChosenValid()) return;
  const view = mode;
  const period = chosen();
  const loaded = await Promise.all(AREAS.map(async (area) => ({ area, items: await area[view](period) })));
  if (mine !== request || view !== mode || period !== chosen()) return;
  rows = [];
  const groups = loaded
    .filter(({ items }) => items.length > 0)
    .map(({ area, items }) =>
      h(
        'div',
        { class: 'panel', id: `update-${area.key}` },
        h('div', { class: 'panel-header' }, h('span', { class: 'panel-title' }, t(area.title))),
        h('ul', { class: 'update-list' }, ...items.map((item) => buildRow(area, item))),
      ),
    );
  $('update-groups').replaceChildren(...groups);
  $('update-empty').hidden = groups.length > 0;
  $('update-save').hidden = groups.length === 0;
  const yearlyThings = view === 'month' && (await hasYearly());
  if (mine === request) $('update-yearly').hidden = !yearlyThings;
}

/** Whether something has a yearly period, which only the year view lists. */
async function hasYearly() {
  const lists = await Promise.all([
    invoke('list_bank_accounts', { person: null }),
    invoke('list_investment_accounts', { person: null }),
    invoke('list_houses', { person: null }),
    invoke('list_debts', { person: null }),
    invoke('list_jobs', { person: null }),
  ]);
  const [bank, investments, houses, debts, jobs] = lists;
  return [bank.accounts, investments.accounts, houses.houses, debts.debts, jobs].some((things) => things.some((thing) => thing.period === 'Yearly'));
}

/**
 * The page opens on the month view, and on the year view when the month has nothing left to fill in: no
 * monthly things, or a saved figure for each. Typed values that were not saved keep the mode.
 */
async function openUpdate() {
  if (drafts.size === 0) {
    const month = $('update-month').value;
    if (MONTH.test(month)) {
      const loaded = await Promise.all(AREAS.map((area) => area.month(month)));
      mode = loaded.flat().every((item) => item.record) ? 'year' : 'month';
    }
  }
  await reloadUpdate();
}

export async function reloadUpdateIfOpen() {
  if (isOpen()) await reloadUpdate();
}

/** Forgets what was typed, as for another project. */
export function resetUpdate() {
  drafts.clear();
  failures.clear();
  mode = 'month';
  $('update-month').value = currentMonth();
  $('update-year').value = currentYear();
}

/** Whether a row holds something to save: a value that differs from what it started with. */
const isChanged = (row) => {
  const values = typed(row);
  return Object.entries(values).some(([name, value]) => value.trim() !== '' && value !== row.start[name]);
};

/** Saves every changed row, one by one, so one refused amount stops no other. */
async function saveAll() {
  if (!isChosenValid()) return;
  const changed = rows.filter(isChanged);
  if (changed.length === 0) {
    showToast(t('Nothing to save.'), 'notice');
    return;
  }
  let saved = 0;
  failures.clear();
  for (const row of changed) {
    const values = typed(row);
    const args = Object.fromEntries(row.area.fields.map((field) => [field.arg, values[field.name]]));
    try {
      await row.area.save(row.item, args);
      drafts.delete(row.key);
      saved += 1;
    } catch (error) {
      drafts.set(row.key, values);
      failures.set(row.key, errorText(error));
    }
  }
  await reloadAfterSave(async () => {
    await onChanged();
    await reloadUpdate();
  });
  if (saved > 0) showToast(tn('{count} item saved.', '{count} items saved.', saved), 'notice');
}

function redraw() {
  failures.clear();
  reloadUpdate().catch((error) => showToast(errorText(error)));
}

function choose(next) {
  if (mode === next) return;
  mode = next;
  rows = [];
  $('update-groups').replaceChildren();
  redraw();
}

export function initUpdate(options) {
  onChanged = options.onChanged;
  resetUpdate();
  submitOnce($('update-form'), saveAll);
  $('update-month').addEventListener('input', redraw);
  $('update-year').addEventListener('input', redraw);
  $('update-mode-month').addEventListener('click', () => choose('month'));
  $('update-mode-year').addEventListener('click', () => choose('year'));
  document.querySelector('[data-section="update"]').addEventListener('click', () => openUpdate().catch((error) => showToast(errorText(error))));
}
