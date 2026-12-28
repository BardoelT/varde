// CSD-025 REQ-15: the Insights page asks Rust for every chart each time it opens.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp } from './harness.js';
import { TAB_PAGES } from './areas.js';

test('test_csd025_ac_15_1_opening_insights_requests_and_draws_every_chart', async () => {
  const app = await openApp();
  const before = Object.fromEntries(TAB_PAGES.map(({ page, insights }) => [page, app.callsOf(insights).length]));
  await app.click(app.item('insights'));
  for (const { page, insights } of TAB_PAGES) {
    await app.click(app.$(`charts-pick-${page}`));
    assert.equal(app.isShown(app.$(`${page}-insights-scroll`)), true, `${page}: the chart is shown`);
    assert.ok(app.$(`${page}-insights-chart`).querySelector('svg .chart-year-group'), `${page}: the chart is drawn`);
    assert.equal(app.callsOf(insights).length, before[page] + 1, `${page}: the figures are requested when the page opens`);
  }
  app.close();
});

test('test_csd025_ac_15_3_figures_follow_changes_when_the_insights_page_opens_again', async () => {
  const app = await openApp();
  await app.click(app.item('income'));
  await app.click(app.item('insights'));
  const groups = () => app.$('income-insights-chart').querySelectorAll('.chart-year-group').length;
  const first = app.bridge.table.get_income_insights.years.length;
  assert.equal(groups(), first);

  // The user changes the figures on another tab: Rust answers differently from now on.
  await app.click(app.item('income'));
  app.bridge.table.get_income_insights = { ...app.bridge.table.get_income_insights, years: app.bridge.table.get_income_insights.years.slice(1) };
  assert.equal(groups(), first, 'nothing is requested while Insights is not shown');

  await app.click(app.item('insights'));
  assert.equal(groups(), first - 1, 'the chart shows what Rust answers now');
  app.close();
});
