// Income insights: the yearly stacked chart on the Income page (CSD-006). Its
// frame (axis, bars, tooltip, loading) is shared with the other charts in
// shared/yearly-chart.js; this file supplies what is specific to income.
import { $ } from '../shared/dom.js';
import { formatAmount, formatLabel } from '../shared/format.js';
import { swatch, noSwatch, legendLabel, nameLabel, tooltipRow } from '../shared/chart.js';
import { createYearlyChart, isNegative, yearLabel } from '../shared/yearly-chart.js';
import { fillLegend, initInsightsTabs, markerDecorator, tooltipFrame } from '../shared/insights-page.js';
import { t } from '../shared/i18n.js';

/** The stacked series, bottom to top: the Rust field, the legend key (the series of its pieces) and the label (in the chosen language). */
const segments = () => [
  ['gross_salary', 'salary', t('Gross salary')],
  ['holiday_pay', 'holiday', t('Holiday pay')],
  ['bonus', 'bonus', t('Bonus')],
];

/** What the bars are split into: the pay components (the default) or the jobs (CSD-006 REQ-19). */
let view = 'component';
/** The last answer of Rust: the job series and the years. */
let answer = null;

const jobs = () => answer?.job_series ?? [];
const jobOf = (key) => jobs().find((job) => job.key === key);

/** The pieces drawn for a year in the current view (`piecesOf` of the chart). */
const piecesOf = (row) => (view === 'job' ? row.job_pieces : row.pieces);

/** How a received piece looks: by component its series names the colour class, by job the stored colour slot does. */
function pieceStyle(row, piece) {
  // The pension saving hangs from the top in both views; it belongs to no part and no job (CSD-006 REQ-26).
  if (piece.series === 'pension') {
    return { cssClass: 'bar-pension', label: `${t('Pension saved')}, ${row.year}, ${formatAmount(row.pension_saved)}` };
  }
  if (view === 'job') {
    const job = jobOf(piece.series);
    const total = row.job_totals.find((entry) => entry.series === piece.series);
    return { cssClass: `bar-slot-${job?.colour_slot ?? 0}`, label: `${job?.name ?? ''}, ${row.year}, ${formatAmount(total?.total_gross ?? '0.00')}` };
  }
  return { cssClass: `bar-${piece.series}` };
}

/** The jobs that have a piece in the year, top of the bar first (CSD-006 REQ-23). */
function jobsTopToBottom(row) {
  const drawn = new Set(row.job_pieces.map((piece) => piece.series));
  return row.job_totals.filter((entry) => drawn.has(entry.series)).reverse();
}

/** Whether a year with entries has a pension saving (CSD-006 REQ-27). */
const hasSaving = (row) => row.entry_count > 0 && (row.pension_saved ?? '0.00') !== '0.00';

/** The description of a year, with the pension figures after it (CSD-006 REQ-27). */
function describe(row) {
  const parts = [describeGross(row)];
  if (hasSaving(row)) parts.push(t('pension saved {amount}', { amount: formatAmount(row.pension_saved) }));
  if (row.marker) parts.push(t('gross after pension {amount}', { amount: formatAmount(row.after_pension) }));
  return parts.join(', ');
}

function describeGross(row) {
  const growth =
    row.growth_percent === null ? t('no growth figure') : t('growth {percent}', { percent: formatLabel(row.growth_label) });
  if (view === 'job') {
    const names = jobsTopToBottom(row)
      .reverse()
      .map((entry) => `${jobOf(entry.series)?.name ?? ''} ${formatAmount(entry.total_gross)}`)
      .join(', ');
    return t('{year}: {jobs}, total gross {total}, {growth}', {
      year: yearLabel(row),
      jobs: names || t('no entries'),
      total: formatAmount(row.total_gross),
      growth,
    });
  }
  return t('{year}: gross salary {salary}, holiday pay {holiday}, bonus {bonus}, total gross {total}, {growth}', {
    year: yearLabel(row),
    salary: formatAmount(row.gross_salary),
    holiday: formatAmount(row.holiday_pay),
    bonus: formatAmount(row.bonus),
    total: formatAmount(row.total_gross),
    growth,
  });
}

/** The rows read like the bar: the top piece first. A year without entries shows the note and no rows. */
function tooltipContent(row) {
  const negative = isNegative(row.growth_label);
  const isEmpty = row.entry_count === 0;
  const pieceRows =
    view === 'job'
      ? jobsTopToBottom(row).flatMap((entry) => {
          const job = jobOf(entry.series);
          return tooltipRow(entry.series, swatch(`slot-${job?.colour_slot ?? 0}`), job?.name ?? '', formatAmount(entry.total_gross));
        })
      : segments().reverse().flatMap(([field, key, label]) => tooltipRow(key, swatch(key), label, formatAmount(row[field])));
  const rows = isEmpty
    ? []
    : [
        ...pieceRows,
        ...tooltipRow(null, noSwatch(), t('Total gross'), formatAmount(row.total_gross)),
        ...(hasSaving(row) ? tooltipRow('pension', swatch('pension'), t('Pension saved'), formatAmount(row.pension_saved)) : []),
        ...(row.marker ? tooltipRow('marker', swatch('marker'), t('Gross after pension'), formatAmount(row.after_pension)) : []),
        ...tooltipRow(null, noSwatch(), t('Growth'), formatLabel(row.growth_label), negative ? 'negative' : ''),
      ];
  return tooltipFrame({ row, partialNote: t('Partial year: entries so far'), emptyNote: t('No entries'), isEmpty, rows });
}

/** The legend: one item per stacked series, the pay components or the jobs, then pension saved when a year has one and the marker; hovering one highlights it in every year. */
function buildLegend() {
  const item = (key, label) => [key, swatch(key), legendLabel(label)];
  const saving = answer?.years.some((row) => row.pieces.some((piece) => piece.series === 'pension'));
  fillLegend('income-insights', [
    ...(view === 'job'
      ? jobs().map((job) => [job.key, swatch(`slot-${job.colour_slot}`), nameLabel(job.name)])
      : segments().map(([, key, label]) => item(key, label))),
    ...(saving ? [item('pension', t('Pension saved'))] : []),
    item('marker', t('Gross after pension')),
  ]);
}

/** Shows the pressed state of the toggle for the current view, and the toggle itself only while there is a chart. */
function syncToggle() {
  $('income-insights-view').hidden = !answer || answer.years.length === 0;
  for (const [id, value] of [['income-insights-view-component', 'component'], ['income-insights-view-job', 'job']]) {
    $(id).setAttribute('aria-pressed', String(view === value));
  }
}

const chart = createYearlyChart({
  id: 'income-insights',
  command: 'get_income_insights',
  get ariaLabel() {
    return t('Income per year');
  },
  onLoaded(data) {
    answer = data;
    buildLegend();
    syncToggle();
  },
  piecesOf,
  pieceStyle,
  describe,
  tooltipContent,
  /** The line at gross after pension, as Rust delivers it (CSD-006 REQ-25). */
  decorate: markerDecorator,
  /** The year, and the growth percentage on a second line, clear of the marker label (CSD-006 REQ-8). */
  labelLines: (row) => [
    { text: yearLabel(row), className: 'chart-year' },
    { text: formatLabel(row.growth_label), className: `chart-percent${isNegative(row.growth_label) ? ' negative' : ''}` },
  ],
});

/** Switches the view without asking Rust again (CSD-006 REQ-19). */
function choose(value) {
  if (view === value) return;
  view = value;
  buildLegend();
  syncToggle();
  chart.redraw();
}

/** Reloads the chart only while the Insights tab is showing (after a project is opened). */
export const reloadIncomeInsightsIfOpen = chart.reloadIfOpen;

export function initIncomeInsights() {
  chart.init();
  $('income-insights-view-component').addEventListener('click', () => choose('component'));
  $('income-insights-view-job').addEventListener('click', () => choose('job'));
  // Opening Insights recomputes the chart (CSD-006 REQ-11) and starts on the pay components (REQ-19).
  initInsightsTabs('income', {
    reload: () => {
      view = 'component';
      return chart.reload();
    },
  });
}
