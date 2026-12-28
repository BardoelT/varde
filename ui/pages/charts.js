// Charts (CSD-042): one chart at a time, chosen with a chip per area, over one range of years. The range
// only leaves years out of what Rust returned; every figure and the scale of the axis stay Rust's.
import { $ } from '../shared/dom.js';
import { setYearRange } from '../shared/yearly-chart.js';

const AREAS = ['income', 'expenses', 'transactions', 'bank', 'investments', 'houses', 'debts'];
const YEAR = /^\d{4}$/;

/** Shows the chart of `area`, hides the others and draws it over the chosen years. */
function choose(area) {
  for (const name of AREAS) {
    $(`${name}-insights`).hidden = name !== area;
    $(`charts-pick-${name}`).setAttribute('aria-pressed', String(name === area));
  }
  // The range may have changed while this chart was hidden.
  applyRange();
}

/** A year field counts when it is empty (no limit) or holds a whole year. */
function applyRange() {
  const from = $('charts-from').value;
  const to = $('charts-to').value;
  // Pressed while nothing limits the years.
  $('charts-all-years').setAttribute('aria-pressed', String(from === '' && to === ''));
  if ([from, to].every((year) => year === '' || YEAR.test(year))) setYearRange({ from, to });
}

/** Empties both year fields. */
function showAllYears() {
  $('charts-from').value = '';
  $('charts-to').value = '';
  applyRange();
}

/** Starts on the first area with every year, as for another project. */
export function resetCharts() {
  $('charts-from').value = '';
  $('charts-to').value = '';
  choose(AREAS[0]);
}

export function initCharts() {
  for (const name of AREAS) $(`charts-pick-${name}`).addEventListener('click', () => choose(name));
  $('charts-from').addEventListener('input', applyRange);
  $('charts-to').addEventListener('input', applyRange);
  $('charts-all-years').addEventListener('click', showAllYears);
  resetCharts();
}
