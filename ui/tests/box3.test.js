// The box 3 table, its settings and the form fields (CSD-044). Rust computes the figures; these
// tests feed the golden answers and check what is shown and what is sent.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp } from './harness.js';
import { exampleReads } from './fixtures.js';

function onReads() {
  const reads = exampleReads();
  reads.get_box3 = reads.box3_example;
  reads.get_box3_marks = { shown: true, excluded: [reads.list_bank_accounts.accounts[0].id], second_homes: [] };
  return reads;
}

async function open(reads = onReads(), handlers = {}) {
  const app = await openApp({ reads, handlers });
  await app.click(app.item('net-worth'));
  return app;
}

const rows = (app) => [...app.$('box3-rows').querySelectorAll('tr')];

test('test_csd044_ac_1_2_nothing_is_shown_while_box_3_is_off', async () => {
  const app = await open(exampleReads());
  assert.equal(app.$('box3-panel').hidden, true);
  assert.equal(app.$('bank-account-box3').hidden, true);
  app.close();
});

test('test_csd044_ac_4_2_a_row_per_year_as_rust_sends_it', async () => {
  const reads = onReads();
  const app = await open(reads);
  assert.equal(app.$('box3-panel').hidden, false);
  assert.equal(rows(app).length, reads.box3_example.years.length);
  const first = app.text(rows(app)[0]);
  assert.match(first, /2027/);
  assert.match(first, /Provisional/);
  assert.match(first, /Room left/);
  assert.doesNotMatch(app.text(rows(app)[1]), /Provisional/);
  app.close();
});

test('test_csd044_ac_8_1_choosing_a_year_shows_what_counted_and_what_did_not', async () => {
  const app = await open();
  assert.equal(app.$('box3-details').children.length, 0);
  await app.click(rows(app)[0].querySelector('button'));
  const details = app.text(app.$('box3-details'));
  for (const text of ['On 1 January 2027', 'Example Student Loan', 'Debts subtracted', 'Example Lodge', 'Own home']) {
    assert.ok(details.includes(text), text);
  }
  assert.equal(rows(app)[0].querySelector('button').getAttribute('aria-expanded'), 'true');
  await app.click(rows(app)[0].querySelector('button'));
  assert.equal(app.$('box3-details').children.length, 0);
  app.close();
});

test('test_csd044_ac_2_2_a_setting_is_saved_in_rust', async () => {
  const reads = onReads();
  const app = await open(reads, { set_box3_settings: () => ({ ...reads.box3_example, enabled: false, years: [] }) });
  app.$('setting-box3').checked = false;
  app.$('setting-box3').dispatchEvent(new app.window.Event('change'));
  await app.settle();
  const sent = app.calls.findLast((call) => call.command === 'set_box3_settings');
  assert.deepEqual(sent.args, { enabled: false, partner: true });
  assert.equal(app.$('box3-panel').hidden, true);
  app.close();
});
