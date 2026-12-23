// Display ACs of CSD-006 (income insights): the tabs of the Income page, the stacked bars, the
// tooltip, the legend and the refresh. The answers are the golden ones of the example project
// (2023 to 2026, 2026 partial) or small series made for one AC. jsdom has no layout, so the
// placement of the tooltip (AC-12.2 to AC-12.4) stays on the manual checklist.
import test from 'node:test';
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { openApp } from './harness.js';
import { emptyReads, exampleReads } from './fixtures.js';

const golden = () => exampleReads().get_income_insights;

/** A year as Rust sends it: `[salary, holiday, bonus]` stacked bottom to top. */
function year(value, [salary, holiday, bonus], { growth = '–', partial = false } = {}) {
  const amount = (text) => Number(text);
  const total = amount(salary) + amount(holiday) + amount(bonus);
  const pieces = [];
  let low = 0;
  for (const [series, text] of [['salary', salary], ['holiday', holiday], ['bonus', bonus]]) {
    if (amount(text) === 0) continue;
    pieces.push({ series, low: low.toFixed(2), high: (low + amount(text)).toFixed(2), hangs: false, rounding: 'none' });
    low += amount(text);
  }
  if (pieces.length) pieces.at(-1).rounding = 'top';
  return {
    year: value, entry_count: total === 0 ? 0 : 1, is_partial: partial, marker: null, pieces,
    gross_salary: salary, holiday_pay: holiday, bonus, total_gross: total.toFixed(2),
    growth_label: growth, growth_percent: growth === '–' ? null : growth.replace(/[+%]/g, ''),
  };
}
const axis = { ticks: [{ value: '0.00', label: '0' }, { value: '50000.00', label: '50k' }] };

async function openInsights(payload) {
  const reads = exampleReads();
  if (payload) reads.get_income_insights = payload;
  const app = await openApp({ reads });
  await app.click(app.item('income'));
  await app.click(app.$('income-tab-insights'));
  return { app, chart: app.$('income-insights-chart'), legend: app.$('income-insights-legend') };
}

const groups = (chart) => [...chart.querySelectorAll('.chart-year-group')];
const pieces = (group) => [...group.querySelectorAll('rect[data-legend], path[data-legend]')];
const tooltip = (chart) => chart.querySelector('.chart-tooltip');
const rows = (app, chart) => {
  const list = tooltip(chart);
  const labels = [...list.querySelectorAll('dt')].map((dt) => app.text(dt));
  const values = [...list.querySelectorAll('dd')].map((dd) => app.text(dd));
  return labels.map((label, index) => [label, values[index]]);
};
async function hover(app, group) {
  group.dispatchEvent(new app.window.MouseEvent('mouseenter'));
  await app.settle();
}
const y2025 = (data) => groups(data)[2];

// ---- REQ-1: the tabs ----

test('test_csd006_ac_1_1_the_first_tab_is_shown_first', async () => {
  const app = await openApp();
  await app.click(app.item('income'));
  assert.equal(app.$('income-tab-jobs').getAttribute('aria-selected'), 'true');
  assert.equal(app.$('income-tab-insights').getAttribute('aria-selected'), 'false');
  assert.equal(app.isShown(app.$('income-jobs')), true);
  assert.equal(app.isShown(app.$('income-insights')), false);
  const titles = app.overviewTitles('income');
  assert.deepEqual(titles, ['Jobs', 'Yearly totals', 'Paychecks and statements']);
  app.close();
});

test('test_csd006_ac_1_2_switching_to_insights_hides_the_first_panel_and_shows_the_chart', async () => {
  const { app, chart } = await openInsights();
  assert.equal(app.$('income-tab-insights').getAttribute('aria-selected'), 'true');
  assert.equal(app.isShown(app.$('income-jobs')), false, 'the first panel is hidden');
  assert.equal(app.isShown(app.$('income-insights')), true);
  assert.equal(app.isShown(app.$('income-insights-scroll')), true);
  assert.ok(chart.querySelector('svg'), 'the chart is drawn');
  app.close();
});

test('test_csd006_ac_1_3_without_jobs_there_is_a_prompt_and_no_tabs', async () => {
  const app = await openApp({ reads: emptyReads() });
  await app.click(app.item('income'));
  assert.equal(app.isShown(app.$('income-empty')), true, 'the prompt to add the first job');
  assert.equal(app.isShown(app.$('job-add-first')), true);
  assert.equal(app.isShown(app.$('income-tab-jobs')), false, 'no tabs');
  assert.equal(app.isShown(app.$('income-tab-insights')), false);
  app.close();
});

// ---- REQ-7: the bars ----

test('test_csd006_ac_7_1_stacked_bars_per_year', async () => {
  const data = golden();
  const { app, chart, legend } = await openInsights();
  const drawn = groups(chart);
  assert.deepEqual(
    [...chart.querySelectorAll('.chart-year')].map((node) => node.textContent),
    ['2023', '2024', '2025', '2026 YTD'],
    'the earliest year on the left, the latest on the right',
  );
  const xs = drawn.map((group) => Number(group.querySelector('.chart-year').getAttribute('x')));
  assert.deepEqual(xs, [...xs].sort((a, b) => a - b));
  drawn.forEach((group, index) => {
    assert.deepEqual(pieces(group).map((piece) => piece.dataset.legend), data.years[index].pieces.map((p) => p.series), `${data.years[index].year}: stacked from the pieces received`);
  });
  assert.deepEqual(pieces(drawn[2]).map((piece) => piece.dataset.legend), ['salary', 'holiday', 'bonus'], 'gross salary, holiday pay and bonus, bottom to top');
  assert.deepEqual([...legend.querySelectorAll('li')].map((item) => app.text(item)), ['Gross salary', 'Holiday pay', 'Bonus', 'Gross after pension']);
  app.close();
});

test('test_csd006_ac_7_2_the_axis_covers_the_largest_year_and_starts_at_zero', async () => {
  const data = golden();
  const { app, chart } = await openInsights();
  const labels = [...chart.querySelectorAll('.chart-axis-label')].map((node) => node.textContent);
  const lines = [...chart.querySelectorAll('.chart-grid, .chart-zero')].map((line) => Number(line.getAttribute('y1')));
  const top = Math.min(...lines);
  const topLabel = labels[lines.indexOf(top)];
  assert.equal(topLabel, data.axis.ticks.at(-1).label, 'the top of the axis is the last tick received');
  assert.ok(Number(data.axis.ticks.at(-1).value) >= Math.max(...data.years.map((row) => Number(row.total_gross))), 'and it holds the largest total gross (48100.00)');
  const zero = chart.querySelector('.chart-zero');
  assert.equal(labels[[...chart.querySelectorAll('.chart-grid, .chart-zero')].indexOf(zero)], '0', 'the axis starts at 0');
  assert.equal(Number(zero.getAttribute('y1')), Math.max(...lines), 'at the bottom');
  const tallest = Math.min(...pieces(groups(chart)[2]).map((piece) => Number(piece.getAttribute('y') ?? 0)).filter((y) => y > 0));
  assert.ok(tallest >= top, 'the tallest bar stays inside the axis');
  app.close();
});

test('test_csd006_ac_7_3_a_gap_year_is_an_empty_slot', async () => {
  const series = { axis, years: [year(2022, ['30000.00', '0.00', '0.00']), year(2023, ['0.00', '0.00', '0.00']), year(2024, ['40000.00', '0.00', '0.00'], { growth: '+33.33%' })] };
  const { app, chart } = await openInsights(series);
  const gap = groups(chart)[1];
  assert.equal(gap.querySelector('.chart-year').textContent, '2023', 'a labelled slot');
  assert.equal(pieces(gap).length, 0, 'without a bar');
  app.close();
});

test('test_csd006_ac_7_4_the_current_year_is_marked', async () => {
  const { app, chart } = await openInsights();
  const last = groups(chart).at(-1);
  assert.ok(last.classList.contains('partial'), 'the lighter fill is the class of a partial year');
  assert.equal(last.querySelector('.chart-year').textContent, '2026 YTD');
  assert.ok(groups(chart).slice(0, -1).every((group) => !group.classList.contains('partial')));
  app.close();
});

// ---- REQ-8: growth labels ----

test('test_csd006_ac_8_2_only_decreases_are_red', async () => {
  const series = {
    axis,
    years: [
      year(2022, ['40000.00', '0.00', '0.00']),
      year(2023, ['39000.00', '0.00', '0.00'], { growth: '-2.50%' }),
      year(2024, ['41500.00', '0.00', '0.00'], { growth: '+6.42%' }),
    ],
  };
  const { app, chart } = await openInsights(series);
  const [, decrease, increase] = [...chart.querySelectorAll('.chart-year-group')].map((group) => group.querySelector('.chart-percent'));
  assert.equal(decrease.textContent, '-2.50%');
  assert.ok(decrease.classList.contains('negative'), 'the label of 2023 uses the negative colour');
  assert.equal(increase.textContent, '+6.42%');
  assert.ok(!increase.classList.contains('negative'), 'the label of 2024 does not');
  app.close();
});

// ---- REQ-9: the tooltip ----

test('test_csd006_ac_9_1_the_tooltip_shows_the_amounts_and_the_growth_without_a_count', async () => {
  const { app, chart } = await openInsights();
  await hover(app, y2025(chart));
  assert.equal(tooltip(chart).classList.contains('is-open'), true);
  assert.equal(app.text(tooltip(chart).querySelector('.tip-title')), '2025');
  assert.deepEqual(rows(app, chart), [
    ['Bonus', '2,500.00'],
    ['Holiday pay', '2,400.00'],
    ['Gross salary', '43,200.00'],
    ['Total gross', '48,100.00'],
    ['Gross after pension', '48,100.00'],
    ['Growth', '+11.86%'],
  ]);
  assert.equal(tooltip(chart).querySelectorAll('.tip-note').length, 0, 'no note and no count of entries');
  app.close();
});

test('test_csd006_ac_9_4_a_year_without_entries_shows_the_note_and_no_count', async () => {
  const series = { axis, years: [year(2022, ['30000.00', '0.00', '0.00']), year(2023, ['0.00', '0.00', '0.00']), year(2024, ['40000.00', '0.00', '0.00'], { growth: '+33.33%' })] };
  const { app, chart } = await openInsights(series);
  await hover(app, groups(chart)[1]);
  assert.equal(tooltip(chart).classList.contains('is-open'), true);
  assert.equal(app.text(tooltip(chart).querySelector('.tip-title')), '2023');
  const notes = [...tooltip(chart).querySelectorAll('.tip-note')].map((note) => app.text(note));
  assert.deepEqual(notes, ['No entries'], 'the note, and no count of entries');
  assert.equal(tooltip(chart).querySelectorAll('dt').length, 0, 'no amount rows');
  app.close();
});

test('test_csd006_ac_9_2_the_tooltip_follows_keyboard_focus', async () => {
  const { app, chart } = await openInsights();
  const group = y2025(chart);
  assert.equal(group.getAttribute('tabindex'), '0', 'a bar is reachable with the Tab key');
  group.dispatchEvent(new app.window.Event('focus'));
  assert.equal(tooltip(chart).classList.contains('is-open'), true);
  assert.equal(app.text(tooltip(chart).querySelector('.tip-title')), '2025');
  assert.equal(rows(app, chart).length, 6, 'the same rows as on hover');
  group.dispatchEvent(new app.window.Event('blur'));
  await sleep(150);
  assert.equal(tooltip(chart).classList.contains('is-open'), false, 'it disappears when focus leaves the bar');
  app.close();
});

test('test_csd006_ac_9_3_the_bar_has_an_accessible_label', async () => {
  const { app, chart } = await openInsights();
  assert.equal(
    y2025(chart).getAttribute('aria-label'),
    '2025: gross salary 43,200.00, holiday pay 2,400.00, bonus 2,500.00, total gross 48,100.00, growth +11.86%, gross after pension 48,100.00',
  );
  app.close();
});

// ---- REQ-11: the figures follow changes ----

test('test_csd006_ac_11_1_the_figures_follow_changes', async () => {
  const { app, chart } = await openInsights();
  assert.match(y2025(chart).getAttribute('aria-label'), /total gross 48,100\.00/);
  await app.click(app.$('income-tab-jobs'));
  const changed = golden();
  Object.assign(changed.years[2], { bonus: '3000.00', total_gross: '48600.00' });
  app.bridge.table.get_income_insights = changed;
  const before = app.callsOf('get_income_insights').length;
  await app.click(app.$('income-tab-insights'));
  assert.equal(app.callsOf('get_income_insights').length, before + 1, 'opening Insights asks Rust again');
  assert.match(y2025(chart).getAttribute('aria-label'), /bonus 3,000\.00, total gross 48,600\.00/);
  app.close();
});

test('test_csd006_ac_11_2_the_last_entry_is_deleted', async () => {
  const { app, chart } = await openInsights();
  assert.ok(chart.children.length > 0);
  await app.click(app.$('income-tab-jobs'));
  app.bridge.table.get_income_insights = { ...golden(), years: [] };
  await app.click(app.$('income-tab-insights'));
  assert.equal(app.isShown(app.$('income-insights-empty')), true);
  assert.equal(app.textOf('income-insights-empty'), 'No income yet. The chart appears once there is a paycheck or an annual statement.');
  assert.equal(app.isShown(app.$('income-insights-scroll')), false);
  assert.equal(chart.querySelectorAll('svg').length, 0, 'no chart is drawn');
  app.close();
});

// ---- REQ-12: swatches and the legend while hovering ----

test('test_csd006_ac_12_1_the_swatches_match_the_legend', async () => {
  const { app, chart, legend } = await openInsights();
  await hover(app, y2025(chart));
  for (const key of ['salary', 'holiday', 'bonus']) {
    const inLegend = legend.querySelector(`[data-legend="${key}"] .swatch`);
    const inTooltip = tooltip(chart).querySelector(`dt[data-legend="${key}"] .swatch`);
    assert.ok(inLegend && inTooltip, `${key}: a swatch in both`);
    assert.equal(inTooltip.className, inLegend.className, `${key}: the same colour`);
  }
  const plain = [...tooltip(chart).querySelectorAll('dt')].filter((dt) => ['Total gross', 'Growth'].includes(app.text(dt)));
  assert.equal(plain.length, 2);
  for (const dt of plain) assert.equal(dt.querySelector('.swatch'), null, `${app.text(dt)}: no swatch`);
  app.close();
});

test('test_csd006_ac_12_5_the_header_legend_stays_while_hovering', async () => {
  const { app, chart, legend } = await openInsights();
  await hover(app, y2025(chart));
  assert.equal(app.isShown(legend), true);
  assert.equal(legend.querySelectorAll('li').length, 4);
  app.close();
});

test('test_csd006_ac_12_6_keyboard_focus_shows_the_same_tooltip_with_the_same_swatches', async () => {
  const { app, chart, legend } = await openInsights();
  y2025(chart).dispatchEvent(new app.window.Event('focus'));
  assert.equal(tooltip(chart).classList.contains('is-open'), true);
  for (const key of ['salary', 'holiday', 'bonus']) {
    assert.equal(tooltip(chart).querySelector(`dt[data-legend="${key}"] .swatch`).className, legend.querySelector(`[data-legend="${key}"] .swatch`).className);
  }
  app.close();
});

// ---- REQ-17 and REQ-18: legend and row order ----

test('test_csd006_ac_17_3_the_legend_lists_the_series_with_their_swatches', async () => {
  const { app, legend } = await openInsights();
  const items = [...legend.querySelectorAll('li')];
  assert.deepEqual(items.map((item) => app.text(item)), ['Gross salary', 'Holiday pay', 'Bonus', 'Gross after pension']);
  assert.deepEqual(items.map((item) => item.querySelector('.swatch').className), ['swatch salary', 'swatch holiday', 'swatch bonus', 'swatch marker']);
  app.close();
});

test('test_csd006_ac_18_1_the_rows_read_like_the_bar', async () => {
  const { app, chart } = await openInsights();
  await hover(app, y2025(chart));
  assert.deepEqual(rows(app, chart).map(([label]) => label), ['Bonus', 'Holiday pay', 'Gross salary', 'Total gross', 'Gross after pension', 'Growth']);
  app.close();
});

// ---- REQ-19 to REQ-24 (v1.5): the view By job ----
// The golden answer holds the jobs "Example Consultancy" (colour slot 1, key job-id-8) and
// "Example Employer" (colour slot 0, key job-id-9); 2023 has only the first, 2026 only the second.

const toggle = (app, which) => app.$(`income-insights-view-${which}`);
async function selectJobs(app) {
  await app.click(toggle(app, 'job'));
}
const pressed = (app, which) => toggle(app, which).getAttribute('aria-pressed');
const legendNames = (app, legend) => [...legend.querySelectorAll('li')].map((item) => app.text(item));
const jobKeys = (group) => pieces(group).map((piece) => piece.dataset.legend);

test('test_csd006_ac_19_1_the_chart_opens_on_the_pay_components', async () => {
  const { app, legend } = await openInsights();
  assert.equal(app.isShown(app.$('income-insights-view')), true);
  assert.equal(pressed(app, 'component'), 'true');
  assert.equal(pressed(app, 'job'), 'false');
  assert.deepEqual(legendNames(app, legend), ['Gross salary', 'Holiday pay', 'Bonus', 'Gross after pension']);
  app.close();
});

test('test_csd006_ac_19_2_switching_to_jobs_stacks_the_bars_per_job_and_names_the_jobs', async () => {
  const { app, chart, legend } = await openInsights();
  const calls = app.callsOf('get_income_insights').length;
  await selectJobs(app);
  assert.equal(pressed(app, 'job'), 'true');
  assert.equal(pressed(app, 'component'), 'false');
  assert.deepEqual(jobKeys(groups(chart)[2]), ['job-id-8', 'job-id-9']);
  assert.deepEqual(legendNames(app, legend), ['Example Consultancy', 'Example Employer', 'Gross after pension']);
  assert.equal(app.callsOf('get_income_insights').length, calls, 'Rust is not asked again');
  app.close();
});

test('test_csd006_ac_19_3_the_view_resets_when_the_tab_is_opened_again', async () => {
  const { app, legend } = await openInsights();
  await selectJobs(app);
  await app.click(app.$('income-tab-jobs'));
  await app.click(app.$('income-tab-insights'));
  assert.equal(pressed(app, 'component'), 'true');
  assert.deepEqual(legendNames(app, legend), ['Gross salary', 'Holiday pay', 'Bonus', 'Gross after pension']);
  app.close();
});

test('test_csd006_ac_19_4_no_toggle_without_entries', async () => {
  const { app } = await openInsights({ axis, job_series: [], years: [] });
  assert.equal(app.isShown(app.$('income-insights-empty')), true);
  assert.equal(app.isShown(app.$('income-insights-view')), false);
  app.close();
});

test('test_csd006_ac_21_1_pieces_per_job_with_the_legend_swatches', async () => {
  const { app, chart, legend } = await openInsights();
  await selectJobs(app);
  const bar = groups(chart)[2];
  assert.deepEqual(jobKeys(bar), ['job-id-8', 'job-id-9'], 'in the order received, bottom to top');
  assert.deepEqual(
    [...legend.querySelectorAll('li .swatch')].map((swatch) => swatch.className),
    ['swatch slot-1', 'swatch slot-0', 'swatch marker'],
  );
  app.close();
});

test('test_csd006_ac_21_2_a_job_without_an_entry_in_a_year_has_no_piece', async () => {
  const { app, chart } = await openInsights();
  await selectJobs(app);
  assert.deepEqual(jobKeys(groups(chart)[0]), ['job-id-8'], '2023: only the consultancy');
  assert.deepEqual(jobKeys(groups(chart)[3]), ['job-id-9'], '2026: only the employer');
  app.close();
});

test('test_csd006_ac_21_3_the_axis_does_not_move_between_the_views', async () => {
  const { app, chart } = await openInsights();
  const axisLabels = () => [...chart.querySelectorAll('.chart-axis-label')].map((node) => node.textContent);
  const before = axisLabels();
  await selectJobs(app);
  assert.deepEqual(axisLabels(), before);
  app.close();
});

test('test_csd006_ac_21_4_a_job_name_is_plain_text', async () => {
  const data = golden();
  const payload = { ...data, job_series: data.job_series.map((job, index) => (index === 0 ? { ...job, name: '<b>Example</b>' } : job)) };
  const { app, chart, legend } = await openInsights(payload);
  await selectJobs(app);
  assert.equal(legend.querySelector('b'), null, 'no markup in the legend');
  assert.equal(app.text(legend.querySelector('li')), '<b>Example</b>');
  await hover(app, y2025(chart));
  assert.equal(tooltip(chart).querySelector('b'), null, 'no markup in the tooltip');
  assert.ok(rows(app, chart).some(([label]) => label === '<b>Example</b>'));
  app.close();
});

test('test_csd006_ac_22_1_the_growth_label_is_the_same_in_both_views', async () => {
  const { app, chart } = await openInsights();
  const labels = () => [...chart.querySelectorAll('.chart-percent')].map((node) => node.textContent);
  const before = labels();
  assert.deepEqual(before, ['–', '+13.16%', '+11.86%', '–']);
  await selectJobs(app);
  assert.deepEqual(labels(), before);
  app.close();
});

test('test_csd006_ac_23_1_the_tooltip_lists_the_jobs_like_the_bar', async () => {
  const { app, chart } = await openInsights();
  await selectJobs(app);
  await hover(app, y2025(chart));
  assert.deepEqual(rows(app, chart), [
    ['Example Employer', '6,100.00'],
    ['Example Consultancy', '42,000.00'],
    ['Total gross', '48,100.00'],
    ['Gross after pension', '48,100.00'],
    ['Growth', '+11.86%'],
  ]);
  const swatches = [...tooltip(chart).querySelectorAll('dt .swatch')].map((swatch) => swatch.className);
  assert.deepEqual(swatches, ['swatch slot-0', 'swatch slot-1', 'swatch marker'], 'the job rows and the marker row have the swatch of their legend item; the others have none');
  app.close();
});

test('test_csd006_ac_23_2_a_gap_year_shows_the_note_in_the_view_by_job', async () => {
  const data = golden();
  const gap = { ...data.years[1], year: 2024, entry_count: 0, pieces: [], job_pieces: [], job_totals: [], total_gross: '0.00', gross_salary: '0.00', holiday_pay: '0.00', bonus: '0.00' };
  const { app, chart } = await openInsights({ ...data, years: [data.years[0], gap, data.years[2]] });
  await selectJobs(app);
  await hover(app, groups(chart)[1]);
  assert.deepEqual([...tooltip(chart).querySelectorAll('.tip-note')].map((note) => app.text(note)), ['No entries']);
  app.close();
});

test('test_csd006_ac_23_3_the_accessible_label_names_the_jobs_and_their_amounts', async () => {
  const { app, chart } = await openInsights();
  await selectJobs(app);
  const label = y2025(chart).getAttribute('aria-label');
  assert.ok(label.includes('Example Consultancy 42,000.00'), label);
  assert.ok(label.includes('Example Employer 6,100.00'), label);
  assert.ok(label.includes('total gross 48,100.00'), label);
  assert.ok(label.includes('growth +11.86%'), label);
  app.close();
});

test('test_csd006_ac_24_1_a_job_has_its_stored_colour_everywhere', async () => {
  const { app, chart, legend } = await openInsights();
  await selectJobs(app);
  const classOf = (node) => node.getAttribute('class');
  for (const [key, slot] of [['job-id-8', 1], ['job-id-9', 0]]) {
    assert.equal(legend.querySelector(`[data-legend="${key}"] .swatch`).className, `swatch slot-${slot}`);
    for (const group of groups(chart)) {
      for (const piece of pieces(group).filter((candidate) => candidate.dataset.legend === key)) {
        assert.ok(classOf(piece).includes(`bar-slot-${slot}`), `${key}: the colour of slot ${slot}`);
      }
    }
  }
  app.close();
});

test('test_csd006_ac_24_2_a_job_with_slot_0_has_the_first_colour', async () => {
  const { app, chart } = await openInsights();
  await selectJobs(app);
  const employer = pieces(groups(chart)[3])[0];
  assert.ok(employer.getAttribute('class').includes('bar-slot-0'));
  app.close();
});

test('test_csd006_ac_24_3_the_colour_does_not_follow_the_position', async () => {
  const data = golden();
  const payload = { ...data, job_series: [data.job_series[1]], years: data.years.map((row) => ({ ...row, job_pieces: row.job_pieces.filter((p) => p.series === 'job-id-9'), job_totals: row.job_totals.filter((p) => p.series === 'job-id-9') })) };
  const { app, legend } = await openInsights(payload);
  await selectJobs(app);
  assert.deepEqual([...legend.querySelectorAll('li .swatch')].map((swatch) => swatch.className), ['swatch slot-0', 'swatch marker']);
  app.close();
});

// ---- REQ-25 to REQ-27: gross after pension ----

/** 2025 with 50,000 of salary and 5,000 saved, and 2024 without a saving. */
function withPension() {
  const plain = { ...year(2024, ['40000.00', '0.00', '0.00']), pension_saved: '0.00', after_pension: '40000.00', marker: { value: '40000.00', label: '40.00k' } };
  const saved = { ...year(2025, ['50000.00', '0.00', '0.00']), pension_saved: '5000.00', after_pension: '45000.00', marker: { value: '45000.00', label: '45.00k' } };
  saved.pieces.push({ series: 'pension', low: '45000.00', high: '50000.00', hangs: true, rounding: 'top' });
  return { axis, job_series: [], years: [plain, saved] };
}

test('test_csd006_ac_25_1_every_year_with_entries_has_a_marker_with_its_label', async () => {
  const { app, chart } = await openInsights(withPension());
  assert.deepEqual([...chart.querySelectorAll('.chart-marker-label')].map((node) => node.textContent), ['40.00k', '45.00k']);
  app.close();
});

test('test_csd006_ac_26_1_pension_saved_is_a_piece_only_in_a_year_with_a_saving', async () => {
  const { app, chart } = await openInsights(withPension());
  const [plain, saved] = groups(chart);
  assert.equal(plain.querySelectorAll('.bar-pension').length, 0);
  assert.equal(saved.querySelectorAll('.bar-pension').length, 1);
  app.close();
});

test('test_csd006_ac_27_1_the_tooltip_shows_the_saving_and_what_is_left', async () => {
  const { app, chart } = await openInsights(withPension());
  await hover(app, groups(chart)[1]);
  assert.deepEqual(rows(app, chart).slice(-4), [
    ['Total gross', '50,000.00'],
    ['Pension saved', '5,000.00'],
    ['Gross after pension', '45,000.00'],
    ['Growth', '–'],
  ]);
  assert.match(groups(chart)[1].getAttribute('aria-label'), /pension saved 5,000\.00, gross after pension 45,000\.00/);
  app.close();
});

test('test_csd006_ac_27_2_the_legend_names_pension_saved_only_with_a_saving', async () => {
  const items = (app, legend) => [...legend.querySelectorAll('li')].map((li) => app.text(li));
  let { app, legend } = await openInsights(withPension());
  assert.deepEqual(items(app, legend), ['Gross salary', 'Holiday pay', 'Bonus', 'Pension saved', 'Gross after pension']);
  app.close();
  ({ app, legend } = await openInsights());
  assert.deepEqual(items(app, legend), ['Gross salary', 'Holiday pay', 'Bonus', 'Gross after pension']);
  app.close();
});
