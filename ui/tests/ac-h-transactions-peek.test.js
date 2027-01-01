// DOM tests of CSD-032 REQ-39: the peek behind a transaction count. Rust selects and counts the transactions;
// the tests check the links, what is asked and what the dialog shows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { ACCOUNTS, GROCERIES, SHOPPING, readsWith, transactionsPage, rowCells } from './transactions-helpers.js';

const RULES = [
  { id: 'r1', text: 'Example Market*', category_id: GROCERIES, transaction_count: 3 },
  { id: 'r2', text: 'Other Shop', category_id: SHOPPING, transaction_count: 0 },
];
const CATEGORIES = [
  { id: GROCERIES, name: 'Groceries', transaction_count: 450 },
  { id: SHOPPING, name: 'Shopping', transaction_count: 0 },
];
const row = (at) => ({
  id: `t${at}`,
  account_id: ACCOUNTS[0].id,
  date: '2026-10-30',
  amount: '-9.00',
  counterparty_name: at === 1 ? '' : `Example Market ${at}`,
  description: 'Example description',
  category_id: GROCERIES,
});
/** The answer of Rust: `count` matches, cut to the rows asked for. */
const matches = (count) => ({ limit }) => ({ rows: Array.from({ length: Math.min(count, limit) }, (_, at) => row(at)), count, total: '-9.00' });

async function page(preferences) {
  const reads = readsWith({ rows: [], count: 0, rules: RULES, categories: CATEGORIES });
  if (preferences) reads.get_preferences = preferences;
  const app = await transactionsPage(reads, { list_rule_transactions: matches(3), list_category_transactions: matches(450) });
  await app.click(app.$('transactions-open-categories'));
  return app;
}

const counts = (app, host) => [...app.document.querySelectorAll(`#${host} .rule-count`)];
const peekRows = (app) => [...app.$('transaction-peek-rows').querySelectorAll('tr')];

test('test_csd032_ac_39_3_the_count_of_a_rule_opens_its_transactions', async () => {
  const app = await page();
  const [some, none] = counts(app, 'transaction-rules');
  assert.equal(app.text(none), '0 transactions');
  assert.equal(none.querySelector('button'), null, 'nothing to open');
  await app.click(some.querySelector('button'));
  assert.equal(app.$('transaction-peek-dialog').open, true);
  assert.deepEqual(app.callsOf('list_rule_transactions').at(-1).args, { ruleId: 'r1', limit: 200 });
  assert.equal(app.textOf('transaction-peek-title'), 'Transactions of Example Market*');
  assert.equal(app.textOf('transaction-peek-count'), '3 transactions');
  assert.equal(peekRows(app).length, 3);
  assert.deepEqual(rowCells(app, peekRows(app)[0]), ['30/10/2026', 'Example Market 0', ACCOUNTS[0].name, '-9.00']);
  assert.equal(rowCells(app, peekRows(app)[1])[1], 'Example description', 'the description without a counterparty');
  assert.equal(app.$('transaction-peek-rows').querySelector('button, select, input'), null, 'read-only');
  assert.equal(app.isShown(app.$('transaction-peek-more')), false);
  await app.click(app.$('transaction-peek-dialog').querySelector('[data-cancel]'));
  assert.equal(app.$('transaction-peek-dialog').open, false);
  app.close();
});

test('test_csd032_ac_39_4_a_long_category_loads_200_more_at_a_time', async () => {
  const app = await page();
  const link = app.document.querySelector('#budgets-table [aria-label="Show the transactions of Groceries"]');
  assert.equal(app.text(link), '450 transactions');
  await app.click(link);
  assert.deepEqual(app.callsOf('list_category_transactions').at(-1).args, { categoryId: GROCERIES, limit: 200 });
  assert.equal(app.textOf('transaction-peek-title'), 'Transactions of Groceries');
  assert.equal(app.textOf('transaction-peek-count'), '450 transactions');
  assert.equal(peekRows(app).length, 200);
  await app.click(app.$('transaction-peek-more'));
  await app.click(app.$('transaction-peek-more'));
  assert.equal(peekRows(app).length, 450);
  assert.equal(app.isShown(app.$('transaction-peek-more')), false);
  app.close();
});

test('test_csd032_ac_39_3_the_dialog_in_dutch', async () => {
  const app = await page({ theme: 'system', language: 'nl', number_format: 'point_comma', discrete_mode: false });
  await app.click(counts(app, 'transaction-rules')[0].querySelector('button'));
  assert.equal(app.textOf('transaction-peek-title'), 'Transacties van Example Market*');
  assert.equal(app.text(app.$('transaction-peek-dialog').querySelector('[data-cancel]')), 'Sluiten');
  app.close();
});

test('test_csd032_ac_39_4_the_dialog_is_as_tall_as_its_rows_need', () => {
  const styles = readFileSync(fileURLToPath(new URL('../styles/components.css', import.meta.url)), 'utf8');
  assert.match(styles, /#transaction-peek-dialog\[open\] \{ height: fit-content; max-height: /);
});

test('test_csd032_ac_39_4_no_style_rule_cuts_a_dialog_table_to_five_rows', async () => {
  const styles = readFileSync(fileURLToPath(new URL('../styles/pages.css', import.meta.url)), 'utf8');
  const limit = styles.split('\n').find((line) => line.includes('tbody tr:nth-child(n + 6)')).replace(/[,{]\s*$/, '');
  const app = await page();
  await app.click(app.document.querySelector('#budgets-table [aria-label="Show the transactions of Groceries"]'));
  assert.equal(peekRows(app)[5].matches(limit), false, 'the sixth row of the peek');
  // The dialog "Suggest rules" has a table of the same kind.
  const suggestions = app.$('transaction-suggest-rows');
  suggestions.innerHTML = '<tr></tr>'.repeat(6);
  assert.equal(suggestions.querySelectorAll('tr')[5].matches(limit), false, 'the sixth suggestion');
  app.close();
});
