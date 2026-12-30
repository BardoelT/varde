// DOM tests of "Active only" on Debts (CSD-011 REQ-37) and Houses (CSD-015 REQ-31). Rust says which rows are
// active; the tests change that flag in the golden answers and check only what is displayed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { openApp } from './harness.js';
import { exampleReads } from './fixtures.js';

const PAGES = [
  { page: 'debts', read: 'list_debts', key: 'debts', one: 'debt', none: 'No active debts.' },
  { page: 'houses', read: 'list_houses', key: 'houses', one: 'house', none: 'No active houses.' },
];

/** The golden project with these rows marked inactive by their position. */
async function open({ read, key, page }, inactive, preferences) {
  const reads = exampleReads();
  reads[read] = { ...reads[read], [key]: reads[read][key].map((row, at) => ({ ...row, active: !inactive(at) })) };
  if (preferences) reads.get_preferences = preferences;
  const app = await openApp({ reads });
  await app.click(app.item(page));
  return app;
}

const rows = (app, one) => [...app.$(`${one}-list`).querySelectorAll(':scope > li')];
/** The names of the rows the style sheet leaves on the landing page; jsdom does not lay out. */
const listed = (app, one) => {
  const narrowed = app.$(`${one}-list`).classList.contains('active-only');
  return rows(app, one).filter((row) => !(narrowed && row.classList.contains('inactive'))).map((row) => app.text(row.querySelector('.job-name')));
};

for (const each of PAGES) {
  const { page, one, none } = each;
  const id = page === 'debts' ? 'csd011_ac_37' : 'csd015_ac_31';

  test(`test_${id}_2_the_button_hides_the_inactive_${page}`, async () => {
    const app = await open(each, (at) => at === 0);
    const all = listed(app, one);
    const button = app.$(`${one}-active-only`);
    const total = app.textOf(`${one}-total-value`);
    assert.equal(app.isShown(button), true);
    await app.click(button);
    assert.equal(button.getAttribute('aria-pressed'), 'true');
    assert.deepEqual(listed(app, one), all.slice(1));
    assert.equal(app.textOf(`${one}-total-value`), total, 'the total is unchanged');
    // It stays on while the user is elsewhere.
    await app.click(app.item('dashboard'));
    await app.click(app.item(page));
    assert.deepEqual(listed(app, one), all.slice(1));
    await app.click(button);
    assert.deepEqual(listed(app, one), all);
    app.close();
  });

  test(`test_${id}_3_no_inactive_${page}_and_no_active_${page}`, async () => {
    const app = await open(each, () => false);
    assert.equal(app.isShown(app.$(`${one}-active-only`)), false);
    app.close();
    const ended = await open(each, () => true);
    assert.equal(ended.isShown(ended.$(`${one}-none-active`)), false);
    await ended.click(ended.$(`${one}-active-only`));
    assert.deepEqual(listed(ended, one), []);
    assert.equal(ended.isShown(ended.$(`${one}-none-active`)), true);
    assert.equal(ended.textOf(`${one}-none-active`), none);
    ended.close();
  });
}

test('test_csd011_ac_37_2_the_style_sheet_hides_on_the_landing_page_only', () => {
  const styles = readFileSync(fileURLToPath(new URL('../styles/pages.css', import.meta.url)), 'utf8');
  assert.match(styles, /\.section\[data-view="landing"\] \.job-list\.active-only > \.inactive \{ display: none; \}/);
});

test('test_csd011_ac_37_2_the_button_and_the_note_in_dutch', async () => {
  const app = await open(PAGES[0], () => true, { theme: 'system', language: 'nl', number_format: 'point_comma', discrete_mode: false });
  assert.equal(app.textOf('debt-active-only'), 'Alleen actief');
  await app.click(app.$('debt-active-only'));
  assert.equal(app.textOf('debt-none-active'), 'Geen actieve schulden.');
  app.close();
});
