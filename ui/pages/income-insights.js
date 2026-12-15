// Income insights: the yearly stacked chart on the Income page (CSD-006). Its
// frame (axis, bars, tooltip, loading) is shared with the other charts in
// shared/yearly-chart.js; this file supplies what is specific to income.
import { $ } from '../shared/dom.js';
import { formatAmount, formatLabel } from '../shared/format.js';
import { svg, swatch, noSwatch, legendLabel, nameLabel, tooltipRow } from '../shared/chart.js';
import { createYearlyChart, isNegative, yearLabel } from '../shared/yearly-chart.js';
import { fillLegend, initInsightsTabs, tooltipFrame, yearLabelLines } from '../shared/insights-page.js';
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

function describe(row) {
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
        ...tooltipRow(null, noSwatch(), t('Growth'), formatLabel(row.growth_label), negative ? 'negative' : ''),
      ];
  return tooltipFrame({ row, partialNote: t('Partial year: entries so far'), emptyNote: t('No entries'), isEmpty, rows });
}

/** The legend: one item per stacked series, the pay components or the jobs; hovering one highlights it in every year. */
function buildLegend() {
  fillLegend(
    'income-insights',
    view === 'job'
      ? jobs().map((job) => [job.key, swatch(`slot-${job.colour_slot}`), nameLabel(job.name)])
      : segments().map(([, key, label]) => [key, swatch(key), legendLabel(label)]),
  );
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
  /** The growth percentage above the bar, the same in both views. */
  decorate(row, { centre, barTop }) {
    const negative = isNegative(row.growth_label);
    return [svg('text', { class: `chart-growth${negative ? ' negative' : ''}`, x: centre, y: barTop - 6 }, formatLabel(row.growth_label))];
  },
  labelLines: yearLabelLines,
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
