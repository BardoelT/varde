// DOM tests of CSD-032 REQ-36: the rules as a table with filters on text and category. Rust sends the rules in order
// with their counts; the page only hides the rows a filter leaves out, so the tests check what is shown.
import test from 'node:test';
import assert from 'node:assert/strict';
import { GROCERIES, SHOPPING, readsWith, transactionsPage, pointer, HOLIDAY_RULE } from './transactions-helpers.js';

const LEISURE = 'cat-leisure';
const CATEGORIES = [
  { id: GROCERIES, name: 'Groceries', transaction_count: 1 },
  { id: SHOPPING, name: 'Shopping', transaction_count: 1 },
  { id: LEISURE, name: 'Leisure', transaction_count: 1 },
];
const THREE_RULES = [
  { id: 'r1', text: 'Example Market*', category_id: GROCERIES, transaction_count: 3 },
  { id: 'r2', text: 'Example Cafe', category_id: LEISURE, transaction_count: 2 },
  { id: 'r3', text: 'Other Shop', category_id: SHOPPING, transaction_count: 1 },
];

const TEXT_HOST = 'transaction-rule-text-filter';
const CATEGORY_HOST = 'transaction-rule-category-filter';

async function rulesPage(rules = THREE_RULES, handlers = {}, tweak = () => {}) {
  const reads = readsWith({ rows: [], count: 0, rules, categories: CATEGORIES });
  tweak(reads);
  const app = await transactionsPage(reads, { move_transaction_rule: null, ...handlers });
  await app.click(app.$('transactions-open-categories'));
  return app;
}

const buttonIn = (app, host) => app.$(host).querySelector('.filter-btn');
const panelIn = (app, host) => app.$(host).querySelector('.filter-panel');
const shownTexts = (app) => [...app.$('transaction-rules').querySelectorAll('tr')].map((row) => app.text(row.querySelector('.rule-text')));
const headers = (app) => [...app.$('transaction-rules-table').querySelectorAll('thead th')].map((cell) => app.text(cell));

async function typeText(app, text) {
  if (!panelIn(app, TEXT_HOST)) await app.click(buttonIn(app, TEXT_HOST));
  const input = panelIn(app, TEXT_HOST).querySelector('input');
  input.value = '';
  await app.typeFilter(input, text);
}

async function tickCategory(app, name) {
  if (!panelIn(app, CATEGORY_HOST)) await app.click(buttonIn(app, CATEGORY_HOST));
  const box = [...panelIn(app, CATEGORY_HOST).querySelectorAll('label')].find((label) => app.text(label) === name).querySelector('input');
  box.checked = !box.checked;
  box.dispatchEvent(new app.window.Event('change', { bubbles: true }));
  await app.settle();
}

const resetPanel = async (app, host) => {
  if (!panelIn(app, host)) await app.click(buttonIn(app, host));
  await app.click(panelIn(app, host).querySelector('.filter-reset'));
};

test('test_csd032_ac_36_1_the_rules_are_a_table', async () => {
  const app = await rulesPage([THREE_RULES[0], { ...HOLIDAY_RULE, text: 'Holiday', category_id: LEISURE }]);
  assert.deepEqual(headers(app), ['Reorder', 'Text', 'Category', 'Period', 'Transactions', 'Actions']);
  const rows = [...app.$('transaction-rules').querySelectorAll('tr')];
  assert.ok(rows[0].querySelector('.drag-handle'), 'a handle in each row');
  assert.ok(rows[0].querySelector('[aria-label="Edit Example Market*"]') && rows[0].querySelector('[aria-label="Delete Example Market*"]'));
  assert.deepEqual(['.rule-text', '.rule-category', '.rule-period', '.rule-count'].map((cell) => app.text(rows[0].querySelector(cell))), ['Example Market*', 'Groceries', '', '3 transactions']);
  assert.deepEqual(['.rule-text', '.rule-category', '.rule-period', '.rule-count'].map((cell) => app.text(rows[1].querySelector(cell))), ['Holiday', 'Leisure', '01/07/2026 – 15/07/2026', '4 transactions']);
  assert.equal(app.$('transaction-rules-table').querySelector('thead [aria-sort]'), null, 'no header sorts');
  assert.ok(![...app.$('transaction-rules-table').querySelectorAll('thead button:not(.icon-btn)')].length, 'no sort controls');
  app.close();
});

test('test_csd032_ac_36_2_a_rule_without_text_is_named_any_transaction', async () => {
  const app = await rulesPage([{ ...HOLIDAY_RULE, to: null }]);
  const row = app.$('transaction-rules').querySelector('tr');
  assert.equal(app.text(row.querySelector('.rule-text')), 'Any transaction');
  assert.equal(app.text(row.querySelector('.rule-period')), 'from 01/07/2026');
  app.close();
});

test('test_csd032_ac_36_3_the_text_filter_keeps_the_rules_whose_text_contains_it', async () => {
  const app = await rulesPage();
  assert.equal(buttonIn(app, TEXT_HOST).getAttribute('aria-label'), 'Filter by text');
  await app.click(buttonIn(app, TEXT_HOST));
  assert.equal(app.text(panelIn(app, TEXT_HOST).querySelector('.filter-field span')), 'Text contains');
  await typeText(app, ' EXAMPLE ');
  assert.deepEqual(shownTexts(app), ['Example Market*', 'Example Cafe']);
  assert.equal(buttonIn(app, TEXT_HOST).getAttribute('aria-label'), 'Filter by text (active)');
  await typeText(app, 't*');
  assert.deepEqual(shownTexts(app), ['Example Market*'], 'the star is an ordinary character');
  app.close();
});

test('test_csd032_ac_36_4_the_category_filter_offers_every_category_and_keeps_the_ticked_ones', async () => {
  const app = await rulesPage();
  await app.click(buttonIn(app, CATEGORY_HOST));
  const offered = [...panelIn(app, CATEGORY_HOST).querySelectorAll('label')].map((label) => app.text(label));
  assert.deepEqual(offered, ['Groceries', 'Shopping', 'Leisure']);
  await tickCategory(app, 'Leisure');
  assert.deepEqual(shownTexts(app), ['Example Cafe']);
  await tickCategory(app, 'Shopping');
  assert.deepEqual(shownTexts(app), ['Example Cafe', 'Other Shop']);
  app.close();
});

test('test_csd032_ac_36_5_the_text_and_category_filters_combine', async () => {
  const app = await rulesPage([...THREE_RULES, { id: 'r4', text: 'Example Gym', category_id: LEISURE, transaction_count: 0 }]);
  await tickCategory(app, 'Leisure');
  assert.deepEqual(shownTexts(app), ['Example Cafe', 'Example Gym']);
  await typeText(app, 'gym');
  assert.deepEqual(shownTexts(app), ['Example Gym']);
  app.close();
});

test('test_csd032_ac_36_6_the_count_of_rules_shows_only_while_a_filter_is_active', async () => {
  const app = await rulesPage();
  assert.equal(app.$('transaction-rules-count').hidden, true);
  await typeText(app, 'example');
  assert.equal(app.isShown(app.$('transaction-rules-count')), true);
  assert.equal(app.textOf('transaction-rules-count'), '2 of 3 rules');
  await resetPanel(app, TEXT_HOST);
  assert.equal(app.$('transaction-rules-count').hidden, true);
  assert.deepEqual(shownTexts(app), ['Example Market*', 'Example Cafe', 'Other Shop']);
  app.close();
});

test('test_csd032_ac_36_7_reordering_is_off_while_a_filter_is_active', async () => {
  const app = await rulesPage();
  await typeText(app, 'example');
  const handles = [...app.$('transaction-rules').querySelectorAll('.drag-handle')];
  for (const handle of handles) {
    assert.equal(handle.getAttribute('aria-disabled'), 'true');
    assert.equal(handle.getAttribute('title'), 'Reset the filter to reorder the rules');
  }
  handles[1].dispatchEvent(new app.window.KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true, cancelable: true }));
  pointer(app, handles[1], 'pointerdown', 60);
  pointer(app, app.document, 'pointermove', 5);
  pointer(app, app.document, 'pointerup', 5);
  await app.settle();
  assert.equal(app.callsOf('move_transaction_rule').length, 0, 'nothing is sent while a filter is active');
  assert.equal(app.$('transaction-rules').classList.contains('sorting'), false);
  await resetPanel(app, TEXT_HOST);
  const free = [...app.$('transaction-rules').querySelectorAll('.drag-handle')];
  assert.equal(free[1].getAttribute('aria-disabled'), null);
  free[1].dispatchEvent(new app.window.KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true, cancelable: true }));
  await app.settle();
  assert.deepEqual(app.callsOf('move_transaction_rule').at(-1).args, { ruleId: 'r2', position: 0 });
  app.close();
});

test('test_csd032_ac_36_8_a_filter_that_matches_nothing_keeps_the_header_and_shows_a_note', async () => {
  const app = await rulesPage();
  await typeText(app, 'nothing like this');
  assert.deepEqual(shownTexts(app), []);
  assert.equal(app.isShown(app.$('transaction-rules-table')), true);
  assert.ok(buttonIn(app, TEXT_HOST) && buttonIn(app, CATEGORY_HOST), 'the filter buttons stay');
  assert.equal(app.isShown(app.$('transaction-rules-nomatch')), true);
  assert.equal(app.textOf('transaction-rules-nomatch'), 'No rules match the filters.');
  assert.equal(app.$('transaction-rules-empty').hidden, true);
  app.close();
});

test('test_csd032_ac_36_9_without_rules_the_empty_note_shows_and_the_table_does_not', async () => {
  const app = await rulesPage([]);
  assert.equal(app.isShown(app.$('transaction-rules-empty')), true);
  assert.equal(app.$('transaction-rules-table').hidden, true);
  assert.equal(app.$('transaction-rules-nomatch').hidden, true);
  assert.equal(app.$(TEXT_HOST).querySelector('.filter-btn'), null, 'no filter buttons');
  app.close();
});

test('test_csd032_ac_36_10_a_filter_changes_nothing_but_the_view', async () => {
  const app = await rulesPage();
  await typeText(app, 'cafe');
  assert.equal(app.text(app.$('transaction-rules').querySelector('.rule-count')), '2 transactions', 'the count of the full list');
  const writes = app.calls.filter((call) => /^(add|edit|delete|move|reapply)_transaction_rule/.test(call.command));
  assert.deepEqual(writes, [], 'a filter writes no rule');
  app.close();
});

test('test_csd032_ac_36_11_the_filters_stay_through_tabs_and_edits_and_reset_with_a_new_project', async () => {
  const app = await rulesPage(THREE_RULES, { new_project: { has_path: true, unsaved_changes: false, undo_label: null, redo_label: null }, delete_transaction_rule: null });
  await typeText(app, 'example');
  await tickCategory(app, 'Leisure');
  await app.click(app.$('transactions-open-categories'));
  await app.click(app.$('transactions-open-categories'));
  assert.deepEqual(shownTexts(app), ['Example Cafe']);
  await app.click(app.$('transaction-rules').querySelector('[aria-label="Delete Example Cafe"]'));
  await app.click(app.$('confirm-ok'));
  assert.equal(buttonIn(app, TEXT_HOST).getAttribute('aria-label'), 'Filter by text (active)', 'the filter stays after a delete');
  assert.equal(app.window.localStorage.length, 0, 'nothing is stored in the browser');
  await app.emit('menu-action', 'project-new');
  assert.equal(buttonIn(app, TEXT_HOST).getAttribute('aria-label'), 'Filter by text');
  assert.equal(buttonIn(app, CATEGORY_HOST).getAttribute('aria-label'), 'Filter by category');
  assert.equal(app.$('transaction-rules-count').hidden, true);
  app.close();
});

test('test_csd032_ac_36_12_an_edited_or_added_rule_follows_the_filter_at_once', async () => {
  const rules = THREE_RULES.map((rule) => ({ ...rule }));
  const app = await rulesPage(rules, {
    edit_transaction_rule: ({ ruleId, text }) => {
      // Rust stores the change; the next read of the overview answers with it
      rules.find((rule) => rule.id === ruleId).text = text;
      return null;
    },
    add_transaction_rule: ({ text, categoryId }) => {
      rules.push({ id: 'r4', text, category_id: categoryId, transaction_count: 0 });
      return { id: 'r4' };
    },
  });
  await typeText(app, 'example');
  assert.deepEqual(shownTexts(app), ['Example Market*', 'Example Cafe']);
  await app.click(app.$('transaction-rules').querySelector('[aria-label="Edit Example Cafe"]'));
  let form = app.$('transaction-rule-form');
  form.elements.text.value = 'Other Cafe';
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(shownTexts(app), ['Example Market*'], 'the edited rule no longer matches');
  await app.click(app.$('transaction-rule-add'));
  form = app.$('transaction-rule-form');
  form.elements.text.value = 'Example Gym';
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(shownTexts(app), ['Example Market*', 'Example Gym'], 'the new rule matches');
  app.close();
});

test('test_csd032_ac_36_13_the_table_and_its_filters_in_dutch', async () => {
  const app = await rulesPage(THREE_RULES, {}, (reads) => {
    reads.get_preferences = { theme: 'system', language: 'nl', number_format: 'point_comma', discrete_mode: false };
  });
  assert.deepEqual(headers(app), ['Volgorde wijzigen', 'Tekst', 'Categorie', 'Periode', 'Transacties', 'Acties']);
  await app.click(buttonIn(app, TEXT_HOST));
  assert.equal(app.text(panelIn(app, TEXT_HOST).querySelector('.filter-field span')), 'Tekst bevat');
  await typeText(app, 'example');
  assert.equal(app.textOf('transaction-rules-count'), '2 van 3 regels');
  assert.equal(app.$('transaction-rules').querySelector('.drag-handle').getAttribute('title'), 'Reset het filter om de regels van volgorde te veranderen');
  await typeText(app, 'zzz');
  assert.equal(app.textOf('transaction-rules-nomatch'), 'Geen regels voldoen aan de filters.');
  app.close();
});
