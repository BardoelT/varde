// DOM tests of CSD-032 REQ-38 (the count of the full Transactions list and "Reset all filters"). Rust filters and
// counts; the tests feed canned answers and check only what is displayed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { readsWith, transactionsPage, bulkRows } from './transactions-helpers.js';

/** Canned answers: 450 transactions, of which a category filter leaves `narrowed` and "Manual only" 7. */
const counted = (narrowed = 23) => ({
  list_transactions: (args) => {
    let count = 450;
    if (args?.manualOnly) count = 7;
    if (args?.filter) count = narrowed;
    return { rows: bulkRows().slice(0, Math.min(3, count)), count, total: '-6.00' };
  },
  list_transaction_ids: ['t1', 't2', 't3'],
});

async function page({ total = 450, language = 'en', handlers = counted(), open = true } = {}) {
  const reads = readsWith({ rows: bulkRows(), count: total });
  reads.get_transactions_overview.summary = { total, categorized: 0, percent_label: total ? '0.00%' : null };
  if (language !== 'en') reads.get_preferences = { theme: 'system', language, number_format: 'point_comma', discrete_mode: false };
  const app = await transactionsPage(reads, total ? handlers : {});
  if (open) await app.click(app.$('transactions-open-transactions'));
  return app;
}

/** Ticks the first category in the filter of the Category column. */
async function filterCategory(app) {
  await app.click(app.$('transaction-entity-filter').querySelector('.filter-btn'));
  await app.click(app.$('transaction-entity-filter').querySelector('input[type="checkbox"]'));
}

const line = (app) => app.textOf('transactions-count');
const resetShown = (app) => app.isShown(app.$('transactions-reset-filters'));

test('test_csd032_ac_38_1_the_count_without_a_filter', async () => {
  const app = await page();
  assert.equal(line(app), '450 transactions');
  assert.equal(resetShown(app), false);
  app.close();
});

test('test_csd032_ac_38_2_the_count_with_a_filter', async () => {
  const app = await page();
  await filterCategory(app);
  assert.equal(line(app), '23 of 450 transactions');
  assert.equal(resetShown(app), true);
  app.close();
});

test('test_csd032_ac_38_3_reset_all_filters_clears_the_columns_and_manual_only', async () => {
  const app = await page();
  await app.click(app.$('transaction-bulk-toggle'));
  await filterCategory(app);
  await app.click(app.$('transaction-amount-filter').querySelector('.filter-btn'));
  await app.typeFilter(app.$('transaction-amount-filter').querySelector('input'), '5');
  await app.click(app.$('transaction-manual-only'));
  await app.click(app.$('transactions-rows').querySelector('input[type="checkbox"]'));
  assert.equal(app.textOf('transactions-bulk-count'), '1 selected');

  await app.click(app.$('transactions-reset-filters'));
  const last = app.callsOf('list_transactions').at(-1).args;
  assert.equal(last.filter, undefined);
  assert.equal(last.manualOnly, undefined);
  assert.equal(app.$('transaction-manual-only').getAttribute('aria-pressed'), 'false');
  assert.equal(app.$('transaction-bulk-toggle').getAttribute('aria-pressed'), 'true');
  assert.equal(app.textOf('transactions-bulk-count'), '0 selected');
  assert.equal(line(app), '450 transactions');
  assert.equal(resetShown(app), false);
  for (const column of ['entity', 'amount']) {
    const button = app.$(`transaction-${column}-filter`).querySelector('.filter-btn');
    assert.doesNotMatch(button.getAttribute('aria-label'), /active/, `${column} is no longer filtered`);
  }
  app.close();
});

test('test_csd032_ac_38_4_a_filter_without_a_match_keeps_the_count_and_the_button', async () => {
  const app = await page({ handlers: counted(0) });
  await filterCategory(app);
  assert.equal(line(app), '0 of 450 transactions');
  assert.equal(resetShown(app), true);
  app.close();
});

test('test_csd032_ac_38_5_not_on_the_landing_page_nor_without_transactions', async () => {
  // The landing page hides the line by CSS, as it does "Load more"; jsdom does not lay out, so read the rule.
  const styles = readFileSync(fileURLToPath(new URL('../styles/pages.css', import.meta.url)), 'utf8');
  assert.match(styles, /\.compact \.list-count,/);
  const landing = await page({ open: false });
  assert.ok(landing.$('transactions-transactions').classList.contains('compact'));
  landing.close();
  const empty = await page({ total: 0 });
  assert.equal(empty.isShown(empty.$('transactions-count-line')), false);
  empty.close();
});

test('test_csd032_ac_38_5_the_line_and_the_button_in_dutch', async () => {
  const app = await page({ language: 'nl' });
  await filterCategory(app);
  assert.equal(line(app), '23 van 450 transacties');
  assert.equal(app.textOf('transactions-reset-filters'), 'Alle filters wissen');
  app.close();
});
