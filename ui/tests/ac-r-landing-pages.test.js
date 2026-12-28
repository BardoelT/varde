// CSD-042: every page is a landing page without tabs, with views that open from it. Rust computes every
// figure, so these tests check which blocks and rows the screen shows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp } from './harness.js';
import { emptyReads, exampleReads } from './fixtures.js';

const PAGES = [
  ['income', ['jobs', 'totals', 'paychecks']],
  ['investments', ['accounts', 'totals', 'statements']],
  ['bank', ['accounts', 'totals', 'entries']],
  ['houses', ['houses', 'totals', 'valuations']],
  ['debts', ['debts', 'totals', 'statements']],
  ['expenses', ['categories', 'totals', 'expenses']],
  ['transactions', ['figures', 'accounts', 'transactions', 'categories', 'manage']],
];
const HIDDEN = { transactions: ['spending', 'rules', 'totals'] };

const viewOf = (app, page) => app.$(page).dataset.view;
const rowsShown = (app, list) => [...app.$(list).children].filter((row) => !row.hidden).map((row) => row.dataset.item);
const nameIn = (app, list, id) => app.document.querySelector(`#${list} [data-open-item="${id}"]`);

test('test_csd042_ac_5_1_each_page_is_a_landing_page_without_tabs', async () => {
  const app = await openApp();
  assert.equal(app.document.querySelector('[role="tab"], [role="tablist"]'), null, 'no tabs anywhere');
  for (const [page, blocks] of PAGES) {
    await app.click(app.item(page));
    assert.equal(viewOf(app, page), 'landing');
    for (const block of blocks) assert.ok(app.isShown(app.$(`${page}-${block}`)), `${page}: ${block} is shown`);
    for (const block of HIDDEN[page] ?? []) assert.equal(app.isShown(app.$(`${page}-${block}`)), false, `${page}: ${block} is not`);
    assert.equal(app.isShown(app.$(`${page}-back`)), false, `${page}: nothing to go back to`);
  }
  app.close();
});

test('test_csd042_ac_5_2_the_landing_page_shows_headline_figures_from_rust', async () => {
  const app = await openApp();
  await app.click(app.item('bank'));
  assert.match(app.textOf('bank-figures'), /Total now\s*4,100\.50/);
  assert.match(app.textOf('bank-figures'), /End of 2027\s*1,500\.00/);
  app.close();
});

test('test_csd042_ac_6_1_see_all_opens_the_records_and_back_returns', async () => {
  const app = await openApp();
  await app.click(app.item('bank'));
  assert.ok(app.$('bank-entries').classList.contains('compact'), 'the landing page shows the newest only');
  await app.click(app.$('bank-open-entries'));
  assert.equal(viewOf(app, 'bank'), 'entries');
  assert.equal(app.$('bank-entries').classList.contains('compact'), false);
  assert.equal(app.isShown(app.$('bank-accounts')), false);
  assert.equal(app.isShown(app.$('bank-totals')), false);
  await app.click(app.$('bank-back'));
  assert.equal(viewOf(app, 'bank'), 'landing');
  assert.ok(app.isShown(app.$('bank-accounts')));
  app.close();
});

test('test_csd042_ac_7_1_an_item_opens_with_only_its_records', async () => {
  const app = await openApp();
  await app.click(app.item('bank'));
  await app.click(nameIn(app, 'bank-account-list', 'id-1'));
  assert.equal(viewOf(app, 'bank'), 'item');
  assert.deepEqual(rowsShown(app, 'bank-account-list'), ['id-1'], 'only that account');
  assert.deepEqual(app.callsOf('list_bank_entries').at(-1).args.filter.ids, ['id-1'], 'Rust filters the records');
  assert.equal(app.isShown(app.$('bank-totals')), false);
  await app.click(app.$('bank-back'));
  assert.equal(viewOf(app, 'bank'), 'landing');
  assert.equal(rowsShown(app, 'bank-account-list').length, app.$('bank-account-list').children.length);
  assert.equal(app.callsOf('list_bank_entries').at(-1).args, undefined, 'the filter is cleared');
  app.close();
});

test('test_csd042_ac_7_2_adding_on_the_page_of_an_item_starts_on_it', async () => {
  const app = await openApp();
  await app.click(app.item('bank'));
  await app.click(nameIn(app, 'bank-account-list', 'id-2'));
  await app.click(app.$('bank-entry-add'));
  assert.equal(app.$('bank-entry-form').elements.account_id.value, 'id-2');
  app.close();
});

test('test_csd042_ac_8_1_another_page_keeps_the_view_and_the_same_page_returns_to_landing', async () => {
  const app = await openApp();
  await app.click(app.item('debts'));
  await app.click(app.$('debts-open-statements'));
  await app.click(app.item('bank'));
  await app.click(app.item('debts'));
  assert.equal(viewOf(app, 'debts'), 'statements', 'kept');
  await app.click(app.item('debts'));
  assert.equal(viewOf(app, 'debts'), 'landing');
  app.close();
});

test('test_csd042_ac_8_2_another_project_returns_every_page_to_its_landing_page', async () => {
  const app = await openApp({ handlers: { open_project: { done: true, status: { has_path: true, unsaved_changes: false } } } });
  await app.click(app.item('transactions'));
  await app.click(app.$('transactions-open-categories'));
  await app.emit('menu-action', 'project-open');
  await app.settle();
  assert.equal(viewOf(app, 'transactions'), 'landing');
  app.close();
});

test('test_csd042_ac_5_3_the_accounts_are_above_the_transactions', async () => {
  const app = await openApp();
  await app.click(app.item('transactions'));
  const [accounts, transactions] = [app.$('transactions-accounts'), app.$('transactions-transactions')];
  assert.ok(app.isShown(accounts));
  assert.ok(accounts.compareDocumentPosition(transactions) & app.window.Node.DOCUMENT_POSITION_FOLLOWING);
  app.close();
});

test('test_csd042_ac_9_1_yearly_totals_show_five_years_with_a_view_of_all', async () => {
  const app = await openApp();
  for (const [page] of PAGES.filter(([name]) => name !== 'transactions')) {
    await app.click(app.item(page));
    assert.ok(app.$(`${page}-totals`).classList.contains('compact'), `${page}: the landing page is limited`);
    await app.click(app.$(`${page}-open-totals`));
    assert.equal(viewOf(app, page), 'totals');
    assert.equal(app.$(`${page}-totals`).classList.contains('compact'), false, `${page}: every year`);
    await app.click(app.$(`${page}-back`));
    assert.equal(viewOf(app, page), 'landing');
  }
  app.close();
});

test('test_csd042_ac_10_1_back_is_in_the_header_next_to_the_title', async () => {
  const app = await openApp();
  for (const [page] of PAGES) assert.equal(app.$(`${page}-back`).parentElement.className, 'section-header', page);
  app.close();
});

test('test_csd042_ac_3_4_new_project_opens_setup_between_dashboard_and_update', async () => {
  const app = await openApp({ handlers: { new_project: { has_path: false, unsaved_changes: false } } });
  assert.deepEqual([...app.document.querySelectorAll('.sidebar-nav .nav-item')].slice(0, 3).map((item) => item.dataset.section), ['dashboard', 'setup', 'update']);
  Object.assign(app.bridge.table, emptyReads());
  await app.emit('menu-action', 'project-new');
  await app.settle();
  assert.equal(app.item('setup').getAttribute('aria-current'), 'page');
  app.close();
});

test('test_csd042_ac_12_1_the_overview_has_ten_categories_and_the_view_has_all', async () => {
  const rows = Array.from({ length: 12 }, (_, index) => ({ category: `c${index}`, name: `Category ${index}`, budget: null, single_month: false, spent: '0.00', remaining: null, bar_percent: null, over: false }));
  const reads = exampleReads();
  reads.get_budgets = { ...reads.get_budgets, rows };
  const app = await openApp({ reads });
  await app.click(app.item('transactions'));
  const limited = () => [...app.$('budgets-rows').querySelectorAll('tr.older')].length;
  assert.equal(limited(), 2, 'two categories are beyond the ten of the landing page');
  assert.ok(app.$('transactions-categories').classList.contains('compact'));
  await app.click(app.$('transactions-open-all-categories'));
  assert.equal(viewOf(app, 'transactions'), 'categories');
  assert.equal(app.$('transactions-categories').classList.contains('compact'), false, 'all of them');
  assert.ok(app.isShown(app.$('transactions-rules')));
  app.close();
});

test('test_csd042_ac_2_3_charts_shows_one_chart_chosen_with_a_chip', async () => {
  const app = await openApp();
  await app.click(app.item('insights'));
  const shown = () => ['income', 'expenses', 'transactions', 'bank', 'investments', 'houses', 'debts'].filter((area) => app.isShown(app.$(`${area}-insights`)));
  assert.deepEqual(shown(), ['income']);
  await app.click(app.$('charts-pick-debts'));
  assert.deepEqual(shown(), ['debts']);
  app.close();
});

test('test_csd042_ac_2_4_the_year_range_limits_every_chart', async () => {
  const app = await openApp();
  await app.click(app.item('insights'));
  const years = (area) => [...app.$(`${area}-insights-chart`).querySelectorAll('.chart-year')].map((node) => app.text(node).slice(0, 4));
  const all = years('bank');
  assert.ok(all.some((year) => year < '2026'), 'the fixture has an earlier year');
  await app.type(app.$('charts-from'), '2026');
  for (const area of ['bank', 'debts', 'expenses']) {
    await app.click(app.$(`charts-pick-${area}`));
    assert.ok(years(area).every((year) => year >= '2026'), area);
  }
  await app.type(app.$('charts-to'), '1900');
  assert.match(app.text(app.$('expenses-insights-chart')), /No figures in these years\./);
  await app.click(app.$('charts-all-years'));
  assert.equal(app.$('charts-from').value + app.$('charts-to').value, '');
  await app.click(app.$('charts-pick-bank'));
  assert.deepEqual(years('bank'), all);
  app.close();
});
