// DOM tests of CSD-032 REQ-37: the dialog to add and edit a transaction by hand. Rust validates and decides the
// category; the tests feed canned answers and check what the dialog shows and sends.
import test from 'node:test';
import assert from 'node:assert/strict';
import { GROCERIES, SHOPPING, BANK, ACCOUNTS, transaction, readsWith, transactionsPage } from './transactions-helpers.js';

const CASH = { id: 'acc-cash', name: 'Example Cash', bank: 'other', transaction_count: 0 };

const todayText = () => {
  const now = new Date();
  const part = (value, length) => String(value).padStart(length, '0');
  return `${part(now.getDate(), 2)}/${part(now.getMonth() + 1, 2)}/${now.getFullYear()}`;
};

const ROW = transaction('t1', '2026-10-30', '-23.97', 'Example Shop', GROCERIES);

async function page({ accounts = [...ACCOUNTS, CASH], rows = [ROW], handlers = {}, tweak = () => {} } = {}) {
  const reads = readsWith({ rows, accounts });
  tweak(reads);
  return transactionsPage(reads, { add_transaction: { id: 'new' }, edit_transaction: { id: 't1' }, ...handlers });
}

const options = (app, select) => [...select.options].map((option) => app.text(option));

test('test_csd032_ac_37_1_the_add_dialog_starts_with_today_and_the_choices', async () => {
  const app = await page();
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  assert.equal(app.$('transaction-dialog').open, true);
  assert.equal(app.textOf('transaction-dialog-title'), 'Add transaction');
  assert.equal(form.elements.date.value, todayText());
  assert.deepEqual(options(app, form.elements.account), ['Choose an account', 'Example Bank', 'Example Savings', 'Example Cash']);
  assert.equal(form.elements.account.value, '', 'no account is chosen when there are several');
  assert.deepEqual(options(app, form.elements.category), ['Automatic', 'Uncategorized', 'Groceries', 'Shopping']);
  assert.equal(form.elements.category.value, 'automatic');
  assert.equal(form.elements.account.disabled, false);
  assert.equal(form.elements.amount.getAttribute('inputmode'), 'decimal', 'an amount field, so Discrete mode hides it (CSD-030 REQ-9)');
  app.close();
});

test('test_csd032_ac_37_1_with_one_account_it_is_preselected', async () => {
  const app = await page({ accounts: [CASH] });
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  assert.deepEqual(options(app, form.elements.account), ['Example Cash']);
  assert.equal(form.elements.account.value, 'acc-cash');
  app.close();
});

test('test_csd032_ac_37_2_a_cash_payment_is_sent_as_typed', async () => {
  const app = await page();
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  form.elements.account.value = 'acc-cash';
  form.elements.date.value = '05/12/2026';
  form.elements.amount.value = '-12.50';
  form.elements.counterparty.value = 'Example Bakery';
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(app.callsOf('add_transaction').at(-1).args, {
    accountId: 'acc-cash',
    date: '05/12/2026',
    amount: '-12.50',
    counterpartyName: 'Example Bakery',
    description: '',
    category: 'automatic',
  });
  assert.equal(app.$('transaction-dialog').open, false);
  assert.ok(app.callsOf('list_transactions').length > 1, 'the list is loaded again');
  app.close();
});

test('test_csd032_ac_37_4_a_chosen_category_is_sent', async () => {
  const app = await page();
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  form.elements.account.value = BANK;
  form.elements.amount.value = '-2.50';
  form.elements.description.value = 'Example';
  await app.choose(form.elements.category, SHOPPING);
  form.requestSubmit();
  await app.settle();
  assert.equal(app.callsOf('add_transaction').at(-1).args.category, SHOPPING);
  await app.click(app.$('transaction-add'));
  const again = app.$('transaction-form');
  again.elements.account.value = BANK;
  again.elements.amount.value = '-2.50';
  again.elements.description.value = 'Example';
  await app.choose(again.elements.category, 'uncategorized');
  again.requestSubmit();
  await app.settle();
  assert.equal(app.callsOf('add_transaction').at(-1).args.category, 'uncategorized');
  app.close();
});

test('test_csd032_ac_37_6_a_rejection_shows_in_the_dialog_and_keeps_it_open', async () => {
  const app = await page({
    handlers: {
      add_transaction: () => {
        throw { code: 'TRANSACTION_AMOUNT_INVALID', message: 'Enter an amount other than zero.' };
      },
    },
  });
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  form.elements.account.value = BANK;
  form.elements.amount.value = '0';
  form.requestSubmit();
  await app.settle();
  assert.equal(app.$('transaction-dialog').open, true);
  assert.equal(app.textOf('transaction-error'), 'Enter an amount other than zero.');
  app.close();
});

test('test_csd032_ac_37_9_add_is_disabled_without_an_account', async () => {
  const app = await page({ accounts: [], rows: [] });
  const button = app.$('transaction-add');
  assert.equal(button.disabled, true);
  assert.equal(button.title, 'Add an account first');
  const withAccount = await page();
  assert.equal(withAccount.$('transaction-add').disabled, false);
  app.close();
  withAccount.close();
});

test('test_csd032_ac_37_10_the_edit_button_opens_the_dialog_with_the_stored_values', async () => {
  const app = await page();
  const edit = app.$('transactions-rows').querySelector('[aria-label="Edit Example Shop"]');
  assert.ok(edit, 'every row has an edit button');
  await app.click(edit);
  const form = app.$('transaction-form');
  assert.equal(app.textOf('transaction-dialog-title'), 'Edit transaction');
  assert.equal(form.elements.account.value, BANK);
  assert.equal(form.elements.account.disabled, true, 'the account cannot be changed');
  assert.equal(form.elements.date.value, '30/10/2026');
  assert.equal(form.elements.amount.value, '-23.97');
  assert.equal(form.elements.counterparty.value, 'Example Shop');
  assert.equal(form.elements.description.value, 'Example description');
  assert.deepEqual(options(app, form.elements.category), ['Uncategorized', 'Groceries', 'Shopping'], 'no Automatic when editing');
  assert.equal(form.elements.category.value, GROCERIES);
  app.close();
});

test('test_csd032_ac_37_10_saving_an_edit_sends_the_id_and_the_typed_fields', async () => {
  const app = await page();
  await app.click(app.$('transactions-rows').querySelector('[aria-label="Edit Example Shop"]'));
  const form = app.$('transaction-form');
  form.elements.amount.value = '-25.00';
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(app.callsOf('edit_transaction').at(-1).args, {
    transactionId: 't1',
    date: '30/10/2026',
    amount: '-25.00',
    counterpartyName: 'Example Shop',
    description: 'Example description',
    category: GROCERIES,
  });
  assert.equal(app.$('transaction-dialog').open, false);
  app.close();
});

test('test_csd032_ac_37_13_an_uncategorized_transaction_is_edited_as_uncategorized', async () => {
  const app = await page({ rows: [transaction('t2', '2026-10-29', '-1.00', 'Example Cafe', null)] });
  await app.click(app.$('transactions-rows').querySelector('[aria-label="Edit Example Cafe"]'));
  const form = app.$('transaction-form');
  assert.equal(form.elements.category.value, 'uncategorized');
  await app.choose(form.elements.category, SHOPPING);
  form.requestSubmit();
  await app.settle();
  const args = app.callsOf('edit_transaction').at(-1).args;
  assert.equal(args.transactionId, 't2');
  assert.equal(args.category, SHOPPING);
  app.close();
});

test('test_csd032_ac_37_14_a_stale_edit_shows_the_rejection_in_the_dialog', async () => {
  const app = await page({
    handlers: {
      edit_transaction: () => {
        throw { code: 'TRANSACTION_NOT_FOUND', message: 'This transaction does not exist.' };
      },
    },
  });
  await app.click(app.$('transactions-rows').querySelector('[aria-label="Edit Example Shop"]'));
  app.$('transaction-form').requestSubmit();
  await app.settle();
  assert.equal(app.$('transaction-dialog').open, true);
  assert.equal(app.textOf('transaction-error'), 'This transaction does not exist.');
  app.close();
});

test('test_csd032_ac_37_17_the_dialog_and_its_errors_in_dutch', async () => {
  const app = await page({
    tweak: (reads) => {
      reads.get_preferences = { theme: 'system', language: 'nl', number_format: 'point_comma', discrete_mode: false };
    },
    handlers: {
      add_transaction: () => {
        throw { code: 'TRANSACTION_TEXT_REQUIRED', message: 'Enter a counterparty or a description.' };
      },
    },
  });
  assert.equal(app.textOf('transaction-add'), 'Transactie toevoegen');
  await app.click(app.$('transaction-add'));
  const form = app.$('transaction-form');
  assert.equal(app.textOf('transaction-dialog-title'), 'Transactie toevoegen');
  assert.deepEqual(options(app, form.elements.account).slice(0, 1), ['Kies een rekening']);
  assert.equal(options(app, form.elements.category)[0], 'Automatisch');
  form.elements.account.value = BANK;
  form.elements.amount.value = '-1.00';
  form.requestSubmit();
  await app.settle();
  assert.equal(app.textOf('transaction-error'), 'Vul een tegenpartij of een omschrijving in.');
  app.close();
  const none = await page({
    accounts: [],
    rows: [],
    tweak: (reads) => {
      reads.get_preferences = { theme: 'system', language: 'nl', number_format: 'point_comma', discrete_mode: false };
    },
  });
  assert.equal(none.$('transaction-add').title, 'Voeg eerst een rekening toe');
  none.close();
});
