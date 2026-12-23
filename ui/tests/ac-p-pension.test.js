// CSD-040: pension savings on the Income page. Rust computes every figure; these tests feed
// canned answers and check what is shown and what is sent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openApp, commandError } from './harness.js';
import { exampleReads } from './fixtures.js';

const alex = { id: 'id-1', name: 'Alex', role: 'adult' };
const sam = { id: 'id-2', name: 'Sam', role: 'adult' };
const kim = { id: 'id-3', name: 'Kim', role: 'child' };

const figures = (over) => ({
  year: 2026, entry_count: 1, gross_salary: '50000.00', holiday_pay: '0.00', bonus: '0.00', total_gross: '50000.00',
  pension_saved: '5000.00', after_pension: '45000.00', tax_saved: '1878.00', room_amount: '6117.00', room_rate: '37.56', ...over,
});
const yearRow = (over) => ({ ...figures(), tax_shown: true, current: true, people: [], ...over });
const household = yearRow({
  total_gross: '100000.00', pension_saved: '7000.00', tax_saved: '2629.20', room_amount: null, room_rate: null,
  people: [
    { person_id: 'id-1', name: 'Alex', ...figures({ pension_saved: '2000.00', tax_saved: '751.20', room_amount: '9117.00' }) },
    { person_id: 'id-2', name: 'Sam', ...figures() },
  ],
});
const saving = { id: 'id-20', person: 'id-2', name: 'Sam', date: '2026-03-15', amount: '5000.00', note: '' };

async function incomePage({ people = [alex, sam, kim], totals = [household], savings = [saving], handlers = {} } = {}) {
  const reads = exampleReads();
  reads.get_household = { ...reads.get_household, people: people.map((person) => ({ ...person, items: [], net_worth: null, income: null, debts: null })) };
  reads.get_owners = {};
  reads.yearly_totals = totals;
  reads.list_pension_savings = savings;
  const app = await openApp({ reads, handlers });
  await app.click(app.item('income'));
  return app;
}

const cells = (app) => [...app.$('totals-rows').querySelectorAll('tr')].map((row) => [...row.children].map((cell) => app.text(cell)));

test('test_csd040_ac_1_1_a_saving_is_added_and_listed', async () => {
  const app = await incomePage({ handlers: { add_pension_saving: saving } });
  assert.ok(app.text(app.$('paycheck-rows')).includes('Sam · Pension saving'));
  assert.ok(app.text(app.$('paycheck-rows')).includes('15/03/2026'));
  await app.click(app.$('paycheck-add'));
  await app.choose(app.$('entry-type'), 'pension');
  const form = app.$('paycheck-form');
  form.elements.saving_person.value = 'id-2';
  await app.type(form.elements.saving_date, '15/03/2026');
  await app.type(form.elements.saving_amount, '5000.00');
  await app.click(app.$('entry-save'));
  assert.deepEqual(app.callsOf('add_pension_saving')[0].args.input, { person_id: 'id-2', date: '15/03/2026', amount: '5000.00', note: '' });
  app.close();
});

test('test_csd040_ac_1_2_only_adults_can_be_chosen', async () => {
  const app = await incomePage();
  await app.click(app.$('paycheck-add'));
  await app.choose(app.$('entry-type'), 'pension');
  const options = [...app.$('paycheck-form').elements.saving_person.options].map((option) => app.text(option));
  assert.deepEqual(options, ['Alex', 'Sam']);
  app.close();
});

test('test_csd040_ac_7_1_the_columns', async () => {
  const app = await incomePage({ people: [sam], totals: [yearRow()] });
  assert.deepEqual(cells(app), [['2026', '50,000.00', '5,000.00', '45,000.00', '1,878.00', '6,117.00 at 37.56%']]);
  assert.equal(app.$('totals-note').hidden, false);
  app.close();
});

test('test_csd040_ac_8_1_a_year_without_rates_shows_a_dash', async () => {
  const app = await incomePage({ people: [sam], totals: [yearRow({ year: 2018, current: false, tax_saved: null, room_amount: null, room_rate: null })] });
  assert.deepEqual(cells(app)[0].slice(4), ['—', '—']);
  app.close();
});

test('test_csd040_ac_9_1_and_9_2_the_current_year_is_open_and_closes', async () => {
  const app = await incomePage();
  assert.deepEqual(cells(app).map((row) => row[0]), ['2026', 'Alex', 'Sam']);
  assert.equal(cells(app)[0][5], '', 'the household row has no room');
  assert.equal(cells(app)[1][5], '9,117.00 at 37.56%');
  await app.click(app.$('totals-rows').querySelector('.row-toggle'));
  assert.deepEqual(cells(app).map((row) => row[0]), ['2026']);
  app.close();
});

test('test_csd040_ac_9_3_a_row_without_people_cannot_be_opened', async () => {
  const app = await incomePage({ totals: [yearRow()] });
  assert.equal(app.$('totals-rows').querySelector('.row-toggle'), null);
  app.close();
});

test('test_csd040_ac_10_1_the_what_if_line', async () => {
  const app = await incomePage({ handlers: { pension_what_if: { saves: '1878.00', costs: '3122.00' } } });
  await app.type(app.$('what-if-amount'), '5000');
  assert.deepEqual(app.callsOf('pension_what_if').at(-1).args, { year: 2026, personId: 'id-1', amount: '5000' });
  assert.equal(app.textOf('what-if-result'), 'This saves 1,878.00 in tax and costs you 3,122.00.');
  app.close();
});

test('test_csd040_ac_11_1_no_tax_columns_or_what_if_outside_euros', async () => {
  const app = await incomePage({ totals: [yearRow({ tax_shown: false, tax_saved: null, room_amount: null, room_rate: null })] });
  assert.equal(cells(app)[0].length, 4);
  assert.ok([...app.$('totals-table').querySelectorAll('th.tax-col')].every((cell) => cell.hidden));
  assert.equal(app.$('what-if').hidden, true);
  app.close();
});

test('test_csd040_ac_2_1_a_refused_saving_shows_the_message_and_stays_open', async () => {
  const app = await incomePage({
    handlers: {
      add_pension_saving: () => {
        throw commandError('PENSION_SAVING_AMOUNT_INVALID', 'Enter an amount above 0.00.');
      },
    },
  });
  await app.click(app.$('paycheck-add'));
  await app.choose(app.$('entry-type'), 'pension');
  await app.click(app.$('entry-save'));
  assert.equal(app.textOf('paycheck-error'), 'Enter an amount above 0.00.');
  assert.equal(app.$('paycheck-dialog').open, true);
  app.close();
});

test('test_csd040_ac_3_1_deleting_a_saving_asks_first', async () => {
  const app = await incomePage({ handlers: { delete_pension_saving: null } });
  await app.click(app.$('paycheck-rows').querySelector('button[aria-label="Delete Sam 15/03/2026"]'));
  assert.equal(app.textOf('confirm-message'), 'The pension saving of 15/03/2026 of Sam will be deleted.');
  await app.click(app.$('confirm-ok'));
  assert.deepEqual(app.callsOf('delete_pension_saving')[0].args, { savingId: 'id-20' });
  app.close();
});

test('test_csd040_ac_9_2_a_click_anywhere_on_the_year_line_toggles_it', async () => {
  const app = await incomePage();
  await app.click(app.$('totals-rows').querySelector('.year-row td'));
  assert.deepEqual(cells(app).map((row) => row[0]), ['2026']);
  app.close();
});

test('test_csd040_ac_15_gross_after_pension_stands_after_pension_saved', async () => {
  const app = await incomePage({ totals: [yearRow({ after_pension: '45000.00' })] });
  const headers = [...app.$('totals-table').querySelectorAll('thead th')].map((th) => app.text(th));
  assert.deepEqual(headers, ['Year', 'Total gross', 'Pension saved', 'Gross after pension', 'Tax saved', 'Room in top bracket']);
  assert.deepEqual(cells(app)[0].slice(0, 4), ['2026', '50,000.00', '5,000.00', '45,000.00']);
  app.close();
});
