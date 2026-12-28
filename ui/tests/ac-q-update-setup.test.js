// CSD-042: the Update page (the figures of one month) and the Setup page of a new project.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp, commandError } from './harness.js';
import { emptyReads, exampleReads } from './fixtures.js';

const MONTH = '2026-08';

async function openUpdate(handlers = {}) {
  const app = await openApp({ handlers });
  await app.click(app.item('update'));
  await app.type(app.$('update-month'), '');
  app.$('update-month').value = '';
  await app.type(app.$('update-month'), MONTH);
  return app;
}

const rowOf = (app, group, name) =>
  [...app.$(`update-${group}`).querySelectorAll('.update-row')].find((row) => app.text(row.querySelector('.job-name')) === name);
const inputs = (row) => [...row.querySelectorAll('input')];
const save = async (app) => app.click(app.$('update-save'));

test('test_csd042_ac_1_1_monthly_items_are_listed_with_what_is_saved_for_the_month', async () => {
  const app = await openUpdate();
  const current = rowOf(app, 'bank', 'Example Current Account');
  assert.equal(inputs(current)[0].value, '2500.50');
  assert.ok(current.querySelector('.update-saved'));
  assert.equal(rowOf(app, 'bank', 'Example Savings'), undefined, 'a yearly account is not listed');
  assert.equal(app.isShown(app.$('update-yearly')), true);
  app.close();
});

test('test_csd042_ac_2_1_only_changed_figures_are_saved', async () => {
  const app = await openUpdate({ update_bank_entry: {} });
  const input = inputs(rowOf(app, 'bank', 'Example Current Account'))[0];
  input.value = '';
  await app.type(input, '2600');
  await save(app);
  assert.deepEqual(app.callsOf('update_bank_entry').map((call) => call.args), [
    { accountId: 'id-1', period: MONTH, newPeriod: MONTH, note: '', balance: '2600' },
  ]);
  assert.equal(app.callsOf('update_investment_statement').length, 0, 'an untouched row is not sent');
  app.close();
});

test('test_csd042_ac_2_2_a_refused_figure_stays_typed_with_its_message', async () => {
  const app = await openUpdate({
    update_bank_entry: () => {
      throw commandError('X_UNKNOWN', 'Enter an amount.');
    },
  });
  const input = inputs(rowOf(app, 'bank', 'Example Current Account'))[0];
  input.value = '';
  await app.type(input, 'abc');
  await save(app);
  const row = rowOf(app, 'bank', 'Example Current Account');
  assert.equal(inputs(row)[0].value, 'abc');
  assert.equal(app.text(row.querySelector('.update-error')), 'Enter an amount.');
  app.close();
});

test('test_csd042_ac_3_1_a_new_empty_project_opens_on_setup', async () => {
  const app = await openApp({ reads: emptyReads() });
  assert.equal(app.isShown(app.$('nav-setup')), true);
  assert.equal(app.item('setup').getAttribute('aria-current'), 'page');
  const add = [...app.$('setup-steps').querySelectorAll('button')].find((button) => app.text(button) === 'Add job');
  await app.click(add);
  assert.equal(app.$('job-dialog').open, true, 'the step opens the dialog of the Income page');
  app.close();
});

test('test_csd042_ac_3_2_finishing_setup_hides_it', async () => {
  const app = await openApp({ reads: emptyReads() });
  await app.click(app.$('setup-finish'));
  assert.equal(app.isShown(app.$('nav-setup')), false);
  assert.equal(app.item('dashboard').getAttribute('aria-current'), 'page');
  app.close();
});

test('test_csd042_ac_3_3_a_project_with_data_has_no_setup', async () => {
  const app = await openApp({ reads: exampleReads() });
  assert.equal(app.isShown(app.$('nav-setup')), false);
  assert.equal(app.item('dashboard').getAttribute('aria-current'), 'page');
  app.close();
});

const YEAR = '2026';
const openYear = async (year = YEAR, handlers = {}) => {
  const app = await openUpdate(handlers);
  await app.click(app.$('update-mode-year'));
  app.$('update-year').value = '';
  await app.type(app.$('update-year'), year);
  return app;
};
const names = (app, group) => [...(app.$(`update-${group}`)?.querySelectorAll('.job-name') ?? [])].map((name) => app.text(name));
const meta = (app, row) => app.text(row.querySelector('.job-meta'));
const ADULTS = { people: [{ id: 'p-1', name: 'Example Adult', role: 'adult' }, { id: 'p-2', name: 'Example Child', role: 'child' }] };

test('test_csd042_ac_13_1_the_year_view_fills_in_the_newest_figure_of_the_year', async () => {
  const app = await openYear();
  assert.ok(names(app, 'bank').includes('Example Old Bank'), 'a yearly account is listed');
  const filled = rowOf(app, 'bank', 'Example Current Account');
  assert.equal(inputs(filled)[0].value, '2500.50');
  assert.match(meta(app, filled), /Last: 2,000\.00 \(2025-12\).*From 2026-08/);
  assert.match(meta(app, rowOf(app, 'bank', 'Example Old Bank')), /No figures in 2025/);
  assert.equal(app.isShown(app.$('update-month-field')), false);
  assert.equal(app.isShown(app.$('update-yearly')), false);
  app.close();

  const earlier = await openYear('2024');
  const current = rowOf(earlier, 'bank', 'Example Current Account');
  assert.match(meta(earlier, current), /Saved as 2024-12/);
  await earlier.type(inputs(current)[0], '900');
  await save(earlier);
  assert.deepEqual(earlier.callsOf('add_bank_entry').at(-1).args, { accountId: 'id-1', period: '2024-12', note: '', balance: '900' });
  earlier.close();
});

test('test_csd042_ac_13_2_a_job_with_a_yearly_period_gets_its_annual_statement', async () => {
  const app = await openYear('2025');
  const job = rowOf(app, 'income', 'Example Consultancy');
  inputs(job)[2].value = '';
  await app.type(inputs(job)[2], '12');
  await save(app);
  const [call] = [...app.callsOf('update_statement'), ...app.callsOf('add_statement')];
  assert.equal(call.args.jobId, 'id-8');
  assert.equal(call.args.amounts.bonus, '12');
  app.close();
});

test('test_csd042_ac_14_1_each_adult_without_a_pension_saving_that_year_gets_a_field', async () => {
  const app = await openYear(YEAR, { get_household: () => ADULTS, list_pension_savings: () => [] });
  assert.deepEqual(names(app, 'pension'), ['Example Adult']);
  await app.type(inputs(rowOf(app, 'pension', 'Example Adult'))[0], '1000');
  await save(app);
  assert.deepEqual(app.callsOf('add_pension_saving').at(-1).args, { input: { person_id: 'p-1', date: '31/12/2026', amount: '1000', note: '' } });
  app.close();
});

test('test_csd042_ac_14_2_every_saving_of_the_year_is_listed_done_or_scheduled', async () => {
  const saving = (id, date, amount) => ({ id, person: 'p-1', name: 'Example Adult', date, amount, note: 'Example' });
  const year = String(new Date().getFullYear() + 1);
  const app = await openYear(year, {
    get_household: () => ADULTS,
    list_pension_savings: () => [saving('s-2', `${year}-11-01`, '700.00'), saving('s-1', '2020-03-01', '500.00')],
  });
  const row = rowOf(app, 'pension', 'Example Adult');
  assert.deepEqual(names(app, 'pension'), ['Example Adult']);
  assert.match(meta(app, row), new RegExp(`Scheduled for 01/11/${year}`));
  inputs(row)[0].value = '';
  await app.type(inputs(row)[0], '600');
  await save(app);
  assert.deepEqual(app.callsOf('update_pension_saving').at(-1).args, {
    savingId: 's-2', input: { person_id: 'p-1', date: `01/11/${year}`, amount: '600', note: 'Example' },
  });
  app.close();

  const done = await openYear('2020', { get_household: () => ADULTS, list_pension_savings: () => [saving('s-1', '2020-03-01', '500.00')] });
  assert.match(meta(done, rowOf(done, 'pension', 'Example Adult')), /Saved on 01\/03\/2020/);
  done.close();
});

test('test_csd042_ac_15_1_the_button_says_save_draft_until_the_year_is_over', async () => {
  const label = async (year) => {
    const app = await openYear(year);
    const text = app.text(app.$('update-save'));
    app.close();
    return text;
  };
  const now = new Date().getFullYear();
  assert.equal(await label(String(now)), 'Save draft');
  assert.equal(await label(String(now + 1)), 'Save draft');
  assert.equal(await label('2025'), 'Save all');
});

test('test_csd042_ac_16_1_the_page_opens_on_year_when_the_month_has_nothing_left_to_fill_in', async () => {
  const empty = { accounts: [], total: '0.00' };
  const app = await openApp({
    handlers: {
      list_bank_accounts: () => empty,
      list_investment_accounts: () => empty,
      list_houses: () => ({ houses: [], total: '0.00' }),
      list_debts: () => ({ debts: [], total: '0.00' }),
      list_jobs: () => [],
    },
  });
  await app.click(app.item('update'));
  assert.equal(app.$('update-mode-year').getAttribute('aria-pressed'), 'true');
  app.close();

  const open = await openApp();
  await open.click(open.item('update'));
  assert.equal(open.$('update-mode-month').getAttribute('aria-pressed'), 'true');
  open.close();
});

test('test_csd042_ac_13_3_the_year_is_picked_from_a_date_picker', async () => {
  const app = await openYear();
  await app.click(app.$('update-year'));
  await app.click(app.document.querySelector('.date-picker [data-choice="2025"]'));
  assert.equal(app.$('update-year').value, '2025');
  assert.equal(app.text(app.$('update-save')), 'Save all');
  app.close();
});
