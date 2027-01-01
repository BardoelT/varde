// The notes of houses, debts, accounts and jobs (CSD-045). Rust keeps and checks them; these tests
// feed the golden answers and check what is shown and what is sent.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp } from './harness.js';
import { exampleReads } from './fixtures.js';

const NOTE = 'Example note\n<b>second line</b>';

function reads() {
  const answers = exampleReads();
  answers.list_bank_accounts.accounts[0].note = NOTE;
  return answers;
}

async function openBank(handlers = {}) {
  const app = await openApp({ reads: reads(), handlers });
  await app.click(app.item('bank'));
  return app;
}

const row = (app) => app.$('bank-account-list').firstElementChild;

test('test_csd045_ac_3_1_the_note_is_part_of_the_item_as_plain_text', async () => {
  const app = await openBank();
  const note = row(app).querySelector('.item-note');
  assert.equal(note.textContent, NOTE);
  assert.equal(note.children.length, 0);
  // The style sheet shows it only in the item view.
  assert.notEqual(app.$('bank').dataset.view, 'item');
  await app.click(row(app).querySelector('[data-open-item]'));
  assert.equal(app.$('bank').dataset.view, 'item');
  app.close();
});

test('test_csd045_ac_3_2_an_item_without_a_note_has_no_note_line', async () => {
  const app = await openApp({ reads: exampleReads() });
  await app.click(app.item('investments'));
  const rows = [...app.$('account-list').children];
  assert.ok(rows.some((tr) => tr.querySelector('.item-note') === null));
  app.close();
});

test('test_csd045_ac_4_1_the_edit_dialog_shows_the_note_and_sends_it_back', async () => {
  const app = await openBank({ update_bank_account: () => ({}) });
  await app.click(row(app).querySelector('.job-actions button'));
  const form = app.$('bank-account-form');
  assert.equal(form.elements.note.value, NOTE);
  form.elements.note.value = 'Another example note';
  form.dispatchEvent(new app.window.Event('submit', { cancelable: true }));
  await app.settle();
  const sent = app.calls.findLast((call) => call.command === 'update_bank_account');
  assert.equal(sent.args.input.note, 'Another example note');
  app.close();
});
