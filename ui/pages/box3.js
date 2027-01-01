// The box 3 table of the Ratios page and its two settings (CSD-044). Rust computes every figure;
// this file lays them out.
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showToast } from '../shared/dom.js';
import { formatAmount } from '../shared/format.js';
import { t } from '../shared/i18n.js';
import { selectedPerson } from '../shared/people.js';
import { initViews, openView } from '../shared/views.js';

/** The years whose items are shown under their row. */
const openYears = new Set();

/** How many years the Ratios page shows; "See all years" shows the rest. */
const LANDING_YEARS = 5;

const REASONS = {
  excluded: 'Excluded',
  own_home: 'Own home',
  own_home_debt: 'Debt of an own home',
  unlinked_mortgage: 'Mortgage without a house',
};

const amountCell = (value) => h('td', { class: 'num' }, formatAmount(value));

/** A row under a year: a name and its amount in the column of the wealth. */
const lineRow = (older, label, amount) =>
  h('tr', { class: `person-row${older}` }, h('th', { scope: 'row', class: 'wrap' }, label), amountCell(amount), h('td', {}), h('td', {}));

/** A named group of lines; nothing when it has none. */
function group(older, title, lines, extra = () => null) {
  if (lines.length === 0) return [];
  return [
    h('tr', { class: `group-row${older}` }, h('th', { scope: 'rowgroup', colspan: '4' }, title)),
    ...lines.map((line) => lineRow(older, [line.name, extra(line)], line.amount)),
  ];
}

/** What a year counted, what was subtracted and what was left out (CSD-044 REQ-8). */
function detailRows(row, older) {
  const reason = (line) => h('span', { class: 'badge' }, t(REASONS[line.reason]));
  return [
    ...group(older, t('Counted'), row.assets),
    ...group(older, t('Debts'), row.debts),
    lineRow(older, t('Debt threshold'), row.threshold),
    lineRow(older, t('Debts subtracted'), row.deducted),
    ...group(older, t('Left out'), row.left_out, reason),
  ];
}

function yearRows(row, index, view) {
  const open = openYears.has(row.year);
  const year = String(row.year);
  const older = index >= LANDING_YEARS ? ' older' : '';
  const toggle = h(
    'button',
    {
      type: 'button',
      class: 'row-toggle',
      'aria-expanded': String(open),
      onClick: () => {
        if (open) openYears.delete(row.year);
        else openYears.add(row.year);
        render(view);
        $('box3-rows').querySelector(`[data-year="${year}"] .row-toggle`)?.focus();
      },
    },
    h('span', { class: 'year-chevron', 'aria-hidden': 'true' }),
    year,
  );
  const main = h(
    'tr',
    { class: `year-row${older}`, 'data-year': year },
    h('th', { scope: 'row' }, toggle, row.provisional ? h('span', { class: 'badge' }, t('Provisional')) : null),
    amountCell(row.wealth),
    amountCell(row.allowance),
    h(
      'td',
      { class: `num${row.above ? ' negative' : ''}` },
      t(row.above ? 'Above by {amount}' : 'Room left {amount}', { amount: formatAmount(row.difference) }),
    ),
  );
  // As in the yearly totals of Income, the whole year line opens and closes it; the button is the keyboard way in.
  main.addEventListener('click', (event) => event.target.closest('button') || toggle.click());
  return open ? [main, ...detailRows(row, older)] : [main];
}

function render(view) {
  // The table is for the whole household, so it is hidden while one person is chosen (REQ-8).
  const shown = view.offered && view.enabled && selectedPerson() === null;
  $('box3-panel').hidden = !shown;
  // A page left on "all years" would be blank once the table is gone.
  if (!shown && $('ratios').dataset.view === 'box3') openView('ratios');
  $('box3-empty').hidden = view.years.length > 0;
  $('box3-table').hidden = view.years.length === 0;
  $('box3-rows').replaceChildren(...view.years.flatMap((row, index) => yearRows(row, index, view)));
}

function renderSettings(view) {
  $('box3-settings').hidden = !view.offered;
  $('setting-box3').checked = view.enabled;
  $('setting-box3-partner-row').hidden = !(view.enabled && view.partner_offered);
  $('setting-box3-partner').checked = view.partner;
}

let saved = { offered: false, enabled: false, partner_offered: false, partner: false, years: [] };

function show(view) {
  saved = view;
  renderSettings(view);
  render(view);
}

export async function reloadBox3() {
  show(await invoke('get_box3'));
}

export function initBox3({ onChanged }) {
  const save = async () => {
    const enabled = $('setting-box3').checked;
    // While the partner row is hidden its value is kept.
    const partner = $('setting-box3-partner-row').hidden ? !saved.partner_offered || saved.partner : $('setting-box3-partner').checked;
    try {
      show(await invoke('set_box3_settings', { enabled, partner }));
    } catch (error) {
      renderSettings(saved);
      showToast(errorText(error));
      return;
    }
    await onChanged();
  };
  initViews('ratios', { landing: ['insights', 'box3'], compact: ['box3'], views: { box3: ['box3'] } });
  $('setting-box3').addEventListener('change', save);
  $('setting-box3-partner').addEventListener('change', save);
  document.querySelector('[data-section="ratios"]').addEventListener('click', () => reloadBox3().catch((error) => showToast(errorText(error))));
}
