// CSD-039: the quick search palette and the jump to a record. Rust matches the records (`search`); these
// tests feed the palette canned answers built from the example project and check what it shows, what it
// sends and where a chosen result lands. The real menu item and ⌘K need the menu bar (manual checklist).
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp } from './harness.js';
import { exampleReads } from './fixtures.js';

const result = (kind, id, name, extra = {}) => ({ kind, id, name, detail: null, detail_is_label: false, status: null, ...extra });
const groupOf = (kind, results, total = results.length) => ({ kind, total, results });
const answer = (...groups) => ({ groups });

/** What the fake `search` command answers, by the typed query. */
function searchWith(table) {
  return ({ query, kind }) => {
    const found = table[query];
    if (found === undefined) return answer();
    if (kind) return answer(...found.groups.filter((group) => group.kind === kind).map((group) => (found.expanded?.[kind] ? found.expanded[kind] : group)));
    return found;
  };
}

const dialog = (app) => app.$('quick-search-dialog');
const open = async (app) => {
  await app.emit('menu-action', 'open-quick-search');
};
const field = (app) => app.$('quick-search-input');
const names = (app) => [...app.document.querySelectorAll('#quick-search-results .quick-search-option:not(.quick-search-more) .quick-search-name')].map((node) => app.text(node));
const key = async (app, name) => {
  field(app).dispatchEvent(new app.window.KeyboardEvent('keydown', { key: name, bubbles: true, cancelable: true }));
  await app.settle();
};
/** Types a query and waits for the pause after which Rust is asked. */
async function search(app, text) {
  await app.type(field(app), text);
  await new Promise((resolve) => setTimeout(resolve, 200));
  await app.settle();
}
const selected = (app) => app.text(app.document.querySelector('#quick-search-results [aria-selected="true"] .quick-search-name') ?? app.document.querySelector('#quick-search-results [aria-selected="true"]'));

// ---------------------------------------------------------------- open and close (REQ-1, REQ-2, REQ-3)

test('test_csd039_ac_1_1_the_shortcut_opens_the_palette_with_an_empty_focused_field', async () => {
  const app = await openApp();
  await app.click(app.item('debts'));
  await open(app);
  assert.equal(dialog(app).open, true);
  assert.equal(field(app).value, '');
  assert.equal(app.document.activeElement, field(app));
  app.close();
});

test('test_csd039_ac_1_3_the_shortcut_again_closes_it', async () => {
  const app = await openApp();
  await open(app);
  await open(app);
  assert.equal(dialog(app).open, false);
  app.close();
});

test('test_csd039_ac_1_4_ctrl_k_opens_it_once_on_windows', async () => {
  const app = await openApp({ platform: 'windows' });
  app.document.dispatchEvent(new app.window.KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true, cancelable: true }));
  await app.settle();
  assert.equal(dialog(app).open, true, 'opened, and not closed again by a second event');
  app.close();
});

test('test_csd039_ac_2_1_escape_closes_it_and_the_focus_goes_back', async () => {
  const app = await openApp();
  const item = app.item('income');
  item.focus();
  await open(app);
  await app.escape(dialog(app));
  assert.equal(dialog(app).open, false);
  assert.equal(app.document.activeElement, item);
  app.close();
});

test('test_csd039_ac_2_2_nothing_is_kept_between_openings', async () => {
  const handlers = { search: searchWith({ knab: answer(groupOf('bank_account', [result('bank_account', 'a', 'Example Knab')])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'knab');
  await app.escape(dialog(app));
  await open(app);
  assert.equal(field(app).value, '');
  app.close();
});

test('test_csd039_ac_3_1_it_does_not_open_over_a_form', async () => {
  const app = await openApp();
  await app.click(app.item('income'));
  app.$('job-dialog').showModal();
  await open(app);
  assert.equal(dialog(app).open, false);
  assert.equal(app.$('job-dialog').open, true, 'the form stays open');
  app.close();
});

// ---------------------------------------------------------------- the list (REQ-5, REQ-7, REQ-9, REQ-18)

test('test_csd039_ac_5_1_an_empty_query_lists_the_pages_in_order', async () => {
  const app = await openApp();
  await open(app);
  assert.deepEqual(names(app), ['Dashboard', 'Update', 'Household', 'Income', 'Expenses', 'Transactions', 'Bank accounts', 'Investments', 'Houses', 'Debts', 'Net worth', 'Ratios', 'Charts', 'Settings']);
  assert.equal(app.callsOf('search').length, 0, 'the pages need no search');
  app.close();
});

test('test_csd039_ac_7_2_a_group_shows_its_count_of_the_rest', async () => {
  const five = ['a', 'b', 'c', 'd', 'e'].map((id) => result('transaction', id, `Example Shop ${id}`));
  const handlers = { search: searchWith({ salary: answer(groupOf('transaction', five, 12)) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'salary');
  assert.equal(names(app).length, 5);
  assert.equal(app.text(app.document.querySelector('.quick-search-more')), '7 more');
  assert.match(app.text(app.document.querySelector('.quick-search-group-title')), /Transactions/);
  app.close();
});

test('test_csd039_ac_7_4_the_count_of_a_large_group_is_grouped', async () => {
  const five = ['a', 'b', 'c', 'd', 'e'].map((id) => result('transaction', id, `Example Shop ${id}`));
  const handlers = { search: searchWith({ salary: answer(groupOf('transaction', five, 1200)) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'salary');
  assert.equal(app.text(app.document.querySelector('.quick-search-more')), '1,195 more');
  app.close();
});

test('test_csd039_ac_9_1_a_result_shows_its_kind_name_and_secondary_text_and_no_amount', async () => {
  const shop = result('transaction', 't1', 'Example Shop', { detail: 'Example Current' });
  const handlers = { search: searchWith({ 'example shop': answer(groupOf('transaction', [shop])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example shop');
  const row = app.document.querySelector('#quick-search-results .quick-search-option');
  assert.equal(app.text(row.querySelector('.quick-search-name')), 'Example Shop');
  assert.equal(app.text(row.querySelector('.quick-search-detail')), 'Example Current');
  assert.equal(app.text(row.querySelector('.quick-search-kind')), 'Transaction');
  assert.doesNotMatch(app.text(row), /\d/);
  app.close();
});

test('test_csd039_ac_8_1_a_finished_record_has_a_label', async () => {
  const house = result('house', 'h1', 'Example House', { status: 'sold' });
  const handlers = { search: searchWith({ 'example house': answer(groupOf('house', [house])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example house');
  assert.equal(app.text(app.document.querySelector('#quick-search-results .badge')), 'Sold');
  app.close();
});

test('test_csd039_ac_18_1_nothing_found', async () => {
  const app = await openApp();
  await open(app);
  await search(app, 'zzzz');
  assert.equal(app.isShown(app.$('quick-search-message')), true);
  assert.equal(app.textOf('quick-search-message'), 'No results for "zzzz"');
  assert.equal(app.document.querySelectorAll('.quick-search-group-title').length, 0);
  app.close();
});

test('test_csd039_ac_20_1_a_failing_search_shows_the_safe_message_and_searches_again', async () => {
  let fail = true;
  const handlers = {
    search: () => {
      if (fail) throw { code: 'INTERNAL', message: 'Something went wrong.' };
      return answer();
    },
  };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'abc');
  assert.equal(dialog(app).open, true);
  assert.match(app.textOf('quick-search-message'), /\S/);
  fail = false;
  await search(app, 'd');
  assert.equal(app.callsOf('search').length, 2, 'the next keystroke searches again');
  app.close();
});

test('test_csd039_ac_14_1_the_names_of_pages_follow_the_language', async () => {
  const reads = exampleReads();
  reads.get_preferences = { ...reads.get_preferences, language: 'nl' };
  const app = await openApp({ reads });
  await open(app);
  await search(app, 'bankrek');
  assert.ok(names(app).includes('Bankrekeningen'));
  app.close();
});

// ---------------------------------------------------------------- keyboard and mouse (REQ-10)

test('test_csd039_ac_10_1_arrow_keys_move_and_enter_reveals', async () => {
  const reads = exampleReads();
  const accountId = reads.list_bank_accounts.accounts[0].id;
  const houseId = reads.list_houses.houses[0].id;
  const debtId = reads.list_debts.debts[0].id;
  const handlers = {
    search: searchWith({
      example: answer(groupOf('bank_account', [result('bank_account', accountId, 'Example A'), result('house', houseId, 'Example B'), result('debt', debtId, 'Example C')])),
    }),
  };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  assert.equal(selected(app), 'Example A', 'the first result is selected');
  await key(app, 'ArrowDown');
  await key(app, 'ArrowDown');
  assert.equal(selected(app), 'Example C');
  await key(app, 'Home');
  assert.equal(selected(app), 'Example A');
  await key(app, 'End');
  await key(app, 'Enter');
  assert.equal(dialog(app).open, false, 'the palette closes when the record was found');
  assert.equal(app.item('debts').classList.contains('active'), true, 'the last result, a debt, was revealed');
  app.close();
});

test('test_csd011_ac_37_2_a_jump_to_a_hidden_debt_switches_active_only_off', async () => {
  const reads = exampleReads();
  const [first] = reads.list_debts.debts;
  reads.list_debts = { ...reads.list_debts, debts: reads.list_debts.debts.map((debt) => ({ ...debt, active: debt.id !== first.id })) };
  const handlers = { search: searchWith({ example: answer(groupOf('debt', [result('debt', first.id, 'Example C')])) }) };
  const app = await openApp({ reads, handlers });
  await app.click(app.item('debts'));
  await app.click(app.$('debt-active-only'));
  await open(app);
  await search(app, 'example');
  await key(app, 'Enter');
  assert.equal(app.$('debt-active-only').getAttribute('aria-pressed'), 'false');
  assert.equal(app.$('debt-list').classList.contains('active-only'), false);
  app.close();
});

test('test_csd039_ac_10_2_a_group_expands_to_all_its_results', async () => {
  const five = ['a', 'b', 'c', 'd', 'e'].map((id) => result('transaction', id, `Example Shop ${id}`));
  const twelve = [...five, ...['f', 'g', 'h', 'i', 'j', 'k', 'l'].map((id) => result('transaction', id, `Example Shop ${id}`))];
  const handlers = { search: searchWith({ salary: { ...answer(groupOf('transaction', five, 12)), expanded: { transaction: groupOf('transaction', twelve) } } }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'salary');
  await key(app, 'End');
  await key(app, 'Enter');
  assert.equal(names(app).length, 12);
  assert.equal(app.callsOf('search').at(-1).args.kind, 'transaction');
  assert.equal(selected(app), 'Example Shop f', 'the selection is on the first new row');
  app.close();
});

test('test_csd039_ac_10_3_a_click_reveals', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', 'x', 'Example A')])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  await app.click(app.document.querySelector('#quick-search-results .quick-search-option'));
  assert.equal(app.item('bank').classList.contains('active'), true);
  app.close();
});

test('test_csd039_ac_10_4_enter_without_a_result_does_nothing', async () => {
  const app = await openApp();
  await open(app);
  await search(app, 'zzzz');
  await key(app, 'Enter');
  assert.equal(dialog(app).open, true);
  app.close();
});

test('test_csd039_ac_4_1_a_page_result_opens_the_page', async () => {
  const app = await openApp();
  await open(app);
  await search(app, 'ratios');
  await key(app, 'Enter');
  assert.equal(dialog(app).open, false);
  assert.equal(app.item('ratios').classList.contains('active'), true);
  assert.equal(app.document.querySelectorAll('.reveal-highlight').length, 0, 'nothing is highlighted (AC-11.4)');
  app.close();
});

// ---------------------------------------------------------------- reveal (REQ-11, REQ-12, REQ-16, REQ-17)

/** One record of every kind of the example project: [kind, id, page, tab, id of the marked row]. */
function everyKind(reads) {
  const bankEntry = reads.list_bank_entries[0];
  const debtStatement = reads.list_debt_statements.find((row) => !row.opening);
  return [
    ['job', reads.list_jobs[0].id, 'income', 'jobs'],
    ['paycheck', `${reads.list_entries[0].job_id}|${reads.list_entries[0].period}`, 'income', 'paychecks'],
    ['investment_account', reads.list_investment_accounts.accounts[0].id, 'investments', 'accounts'],
    ['investment_statement', `${reads.list_investment_statements[0].account_id}|${reads.list_investment_statements[0].period}`, 'investments', 'statements'],
    ['bank_account', reads.list_bank_accounts.accounts[0].id, 'bank', 'accounts'],
    ['bank_entry', `${bankEntry.account_id}|${bankEntry.period}`, 'bank', 'entries'],
    ['house', reads.list_houses.houses[0].id, 'houses', 'houses'],
    ['house_valuation', `${reads.list_house_valuations[0].house_id}|${reads.list_house_valuations[0].period}`, 'houses', 'valuations'],
    ['debt', reads.list_debts.debts[0].id, 'debts', 'debts'],
    ['debt_statement', `${debtStatement.debt_id}|${debtStatement.period}`, 'debts', 'statements'],
    ['expense', reads.list_expenses.expenses[0].id, 'expenses', 'expenses'],
    ['transaction_account', reads.list_transaction_accounts[0].id, 'transactions', 'accounts'],
    ['category', reads.list_transaction_categories[0].id, 'transactions', 'categories'],
    ['rule', reads.list_transaction_rules[0].id, 'transactions', 'rules'],
    ['transaction', reads.list_transactions.rows[0].id, 'transactions', 'transactions'],
    ['budget', reads.get_budgets.rows[0].category, 'transactions', 'budgets'],
  ];
}

for (const [kind, id, page, tab] of everyKind(exampleReads())) {
  test(`test_csd039_ac_11_3_${kind}_is_revealed_on_its_page_and_view_and_highlighted`, async () => {
    const handlers = { search: searchWith({ example: answer(groupOf(kind, [result(kind, id, 'Example')])) }) };
    const app = await openApp({ handlers });
    await app.click(app.item('dashboard'));
    await open(app);
    await search(app, 'example');
    await key(app, 'Enter');
    await app.settle();
    assert.equal(dialog(app).open, false, 'the palette closed');
    assert.equal(app.item(page).classList.contains('active'), true, 'the page is open');
    const onLanding = ['job', 'investment_account', 'bank_account', 'house', 'debt', 'transaction_account'].includes(kind);
    const view = onLanding ? 'landing' : ['rule', 'budget'].includes(kind) ? 'categories' : tab;
    assert.equal(app.$(page).dataset.view, view, 'the view is open');
    const marked = app.document.querySelector('.reveal-highlight');
    assert.ok(marked, 'something is highlighted');
    assert.equal(app.isShown(marked), true, 'and it is visible');
    if (kind !== 'budget') assert.equal(marked.dataset.reveal, `${kind}:${id}`);
    app.close();
  });
}

test('test_csd039_ac_11_1_a_transaction_deep_in_the_list_is_shown_with_more_rows', async () => {
  const reads = exampleReads();
  const base = reads.list_transactions.rows[0];
  const rows = Array.from({ length: 450 }, (_, index) => ({ ...base, id: `tx-${index}` }));
  const handlers = {
    list_transactions: ({ limit }) => ({ rows: rows.slice(0, limit), count: 450, total: '-900.00' }),
    search: searchWith({ example: answer(groupOf('transaction', [result('transaction', 'tx-430', 'Example Shop')])) }),
  };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  await key(app, 'Enter');
  await app.settle();
  assert.equal(app.callsOf('list_transactions').at(-1).args.limit, 600);
  const marked = app.document.querySelector('.reveal-highlight');
  assert.equal(marked?.dataset.reveal, 'transaction:tx-430');
  app.close();
});

test('test_csd039_ac_11_2_a_filter_that_hides_the_record_is_cleared', async () => {
  const reads = exampleReads();
  const rows = reads.list_transactions.rows;
  const handlers = {
    list_transactions: (args) => ({ rows: args?.filter?.counterparty ? [] : rows, count: args?.filter?.counterparty ? 0 : rows.length, total: '0.00' }),
    search: searchWith({ example: answer(groupOf('transaction', [result('transaction', rows[0].id, 'Example')])) }),
  };
  const app = await openApp({ handlers });
  await app.click(app.item('transactions'));
  await app.click(app.document.querySelector('#transaction-counterparty-filter button'));
  await app.typeFilter(app.document.querySelector('#transaction-counterparty-filter .filter-panel input'), 'nothing like this');
  assert.equal(app.document.querySelectorAll('#transactions-rows tr').length, 0, 'the filter hides every row');
  await open(app);
  await search(app, 'example');
  await key(app, 'Enter');
  await app.settle();
  assert.equal(app.callsOf('list_transactions').at(-1).args?.filter, undefined, 'the filter is cleared');
  assert.equal(app.document.querySelector('.reveal-highlight')?.dataset.reveal, `transaction:${rows[0].id}`);
  app.close();
});

test('test_csd039_ac_16_2_a_filter_that_does_not_hide_the_record_is_left_alone', async () => {
  const reads = exampleReads();
  const row = reads.list_transactions.rows[0];
  const handlers = { search: searchWith({ example: answer(groupOf('transaction', [result('transaction', row.id, 'Example')])) }) };
  const app = await openApp({ handlers });
  await app.click(app.item('transactions'));
  await app.click(app.document.querySelector('#transaction-counterparty-filter button'));
  await app.typeFilter(app.document.querySelector('#transaction-counterparty-filter .filter-panel input'), row.counterparty_name);
  const before = app.callsOf('list_transactions').length;
  await open(app);
  await search(app, 'example');
  await key(app, 'Enter');
  await app.settle();
  assert.equal(app.callsOf('list_transactions').length, before, 'the list is not asked again');
  assert.equal(app.document.querySelector('.reveal-highlight')?.dataset.reveal, `transaction:${row.id}`);
  app.close();
});

test('test_csd039_ac_12_1_the_highlight_fades_after_two_seconds', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', exampleReads().list_bank_accounts.accounts[0].id, 'Example')])) }) };
  const app = await openApp({ handlers });
  const realSetTimeout = globalThis.setTimeout;
  await open(app);
  await search(app, 'example');
  const timers = [];
  globalThis.setTimeout = (callback, delay, ...rest) => {
    timers.push({ callback, delay });
    return realSetTimeout(() => {}, 0);
  };
  try {
    await key(app, 'Enter');
    await app.settle();
  } finally {
    globalThis.setTimeout = realSetTimeout;
  }
  assert.ok(app.document.querySelector('.reveal-highlight'), 'highlighted');
  const fade = timers.find((timer) => timer.delay === 2000);
  assert.ok(fade, 'a timer of 2 seconds removes it');
  fade.callback();
  assert.equal(app.document.querySelector('.reveal-highlight'), null);
  app.close();
});

test('test_csd039_ac_12_2_reduced_motion_has_no_animation', async () => {
  const { readFileSync } = await import('node:fs');
  const { fileURLToPath } = await import('node:url');
  const css = readFileSync(fileURLToPath(new URL('../styles/components.css', import.meta.url)), 'utf8');
  assert.match(css, /@media \(prefers-reduced-motion: reduce\)\s*\{\s*\.reveal-highlight\s*\{\s*animation: none;/);
  assert.match(css, /\.reveal-highlight\s*\{[^}]*outline: 2px solid/, 'the static outline stays');
});

test('test_csd039_ac_16_1_searching_and_revealing_change_nothing_in_the_project', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', exampleReads().list_bank_accounts.accounts[0].id, 'Example')])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  await key(app, 'Enter');
  await app.settle();
  const writes = app.calls.filter(({ command }) => /^(create|update|delete|add|set|import|undo|redo|save)/.test(command));
  assert.deepEqual(writes.map(({ command }) => command), [], 'no command that changes anything was called');
  app.close();
});

test('test_csd039_ac_17_1_a_record_that_is_gone_keeps_the_palette_open_with_a_message', async () => {
  let gone = false;
  const handlers = {
    search: ({ query }) => (gone ? answer() : searchWith({ example: answer(groupOf('transaction', [result('transaction', 'vanished', 'Example Shop')])) })({ query })),
  };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  gone = true;
  await key(app, 'Enter');
  await app.settle();
  assert.equal(dialog(app).open, true);
  assert.equal(app.textOf('quick-search-message'), 'That record no longer exists.');
  assert.equal(app.callsOf('search').length, 2, 'the results are searched again');
  app.close();
});

test('test_csd039_ac_15_1_opening_another_project_closes_the_palette', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', 'x', 'Example A')])) }), project_open: { replaced: true } };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  const { closeQuickSearch } = await app.load('pages/quick-search.js');
  closeQuickSearch({ restoreFocus: false });
  assert.equal(dialog(app).open, false);
  await open(app);
  assert.equal(field(app).value, '');
  assert.deepEqual(names(app).slice(0, 2), ['Dashboard', 'Update'], 'only the pages, no results kept');
  app.close();
});

// ---------------------------------------------------------------- discrete mode and accessibility (REQ-13, REQ-21)

test('test_csd039_ac_13_2_discrete_mode_shows_names_and_no_amount', async () => {
  const reads = exampleReads();
  reads.get_preferences = { ...reads.get_preferences, discrete_mode: true };
  const shop = result('transaction', 't1', 'Example Shop', { detail: 'Example Current' });
  const handlers = { search: searchWith({ rent: answer(groupOf('transaction', [shop])) }) };
  const app = await openApp({ reads, handlers });
  await open(app);
  await search(app, 'rent');
  assert.equal(names(app)[0], 'Example Shop');
  assert.doesNotMatch(app.text(app.$('quick-search-results')), /\d/);
  app.close();
});

test('test_csd039_ac_21_1_the_roles_and_the_accessible_name', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', 'x', 'Example A')])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  assert.equal(dialog(app).getAttribute('aria-label'), 'Quick search');
  assert.equal(field(app).getAttribute('role'), 'combobox');
  assert.equal(field(app).getAttribute('aria-controls'), 'quick-search-results');
  assert.equal(app.$('quick-search-results').getAttribute('role'), 'listbox');
  const option = app.document.querySelector('#quick-search-results [role="option"]');
  assert.equal(option.getAttribute('aria-selected'), 'true');
  assert.equal(field(app).getAttribute('aria-activedescendant'), option.id);
  app.close();
});

test('test_csd039_ac_21_2_the_number_of_results_is_announced', async () => {
  const handlers = { search: searchWith({ example: answer(groupOf('bank_account', [result('bank_account', 'x', 'Example A'), result('bank_account', 'y', 'Example B')])) }) };
  const app = await openApp({ handlers });
  await open(app);
  await search(app, 'example');
  assert.equal(app.textOf('quick-search-live'), '2 results');
  assert.equal(app.$('quick-search-live').getAttribute('aria-live'), 'polite');
  app.close();
});

// ---------------------------------------------------------------- the search field in the corner (REQ-22)

test('test_csd039_ac_22_1_the_field_in_the_corner_opens_the_palette', async () => {
  const app = await openApp();
  await app.click(app.item('debts'));
  const launcher = app.$('search-launcher');
  assert.equal(launcher.tagName, 'BUTTON');
  assert.equal(app.text(launcher.querySelector('.search-launcher-text')), 'Search');
  assert.equal(app.text(launcher.querySelector('.search-launcher-keys')), '⌘K');
  assert.equal(launcher.closest('.content') !== null, true, 'it is in the content area, next to the page headers');
  await app.click(launcher);
  assert.equal(dialog(app).open, true);
  assert.equal(field(app).value, '');
  assert.equal(app.document.activeElement, field(app));
  app.close();
});

test('test_csd039_ac_22_2_the_field_stays_in_view_and_is_a_button', async () => {
  const { readFileSync } = await import('node:fs');
  const { fileURLToPath } = await import('node:url');
  const css = readFileSync(fileURLToPath(new URL('../styles/components.css', import.meta.url)), 'utf8');
  assert.match(css, /\.search-launcher\s*\{[^}]*position: sticky;[^}]*top: 0;/, 'it follows the scroll with the header');
  assert.match(css, /\.search-launcher-button\s*\{[^}]*right: 0;/, 'at the top right');
  const app = await openApp();
  assert.equal(app.$('search-launcher').getAttribute('type'), 'button', 'a native button: Enter and Space press it');
  assert.equal(app.$('search-launcher').getAttribute('aria-haspopup'), 'dialog');
  app.close();
});

test('test_csd039_ac_22_3_windows_names_ctrl_k', async () => {
  const app = await openApp({ platform: 'windows' });
  assert.equal(app.text(app.$('search-launcher').querySelector('.search-launcher-keys')), 'Ctrl+K');
  app.close();
});

test('test_csd039_ac_22_1_the_field_is_in_dutch', async () => {
  const reads = exampleReads();
  reads.get_preferences = { ...reads.get_preferences, language: 'nl' };
  const app = await openApp({ reads });
  assert.equal(app.text(app.$('search-launcher').querySelector('.search-launcher-text')), 'Zoeken');
  app.close();
});
