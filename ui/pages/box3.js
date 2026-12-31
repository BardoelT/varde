// The box 3 table of the Net worth page and its two settings (CSD-044). Rust computes every figure;
// this file lays them out.
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showToast } from '../shared/dom.js';
import { formatAmount } from '../shared/format.js';
import { t } from '../shared/i18n.js';
import { selectedPerson } from '../shared/people.js';

/** The year whose items are shown under the table, or `null`. */
let openYear = null;

const REASONS = {
  excluded: 'Excluded',
  own_home: 'Own home',
  own_home_debt: 'Debt of an own home',
  unlinked_mortgage: 'Mortgage without a house',
};

const amountCell = (value) => h('td', { class: 'num' }, formatAmount(value));

function yearRow(row, view) {
  const open = row.year === openYear;
  return h(
    'tr',
    {},
    h(
      'th',
      { scope: 'row' },
      h('button', { type: 'button', class: 'link-button', 'aria-expanded': String(open), onclick: () => toggle(row.year, view) }, String(row.year)),
      row.provisional ? h('span', { class: 'badge' }, t('Provisional')) : null,
    ),
    amountCell(row.wealth),
    amountCell(row.allowance),
    h(
      'td',
      { class: `num${row.above ? ' negative' : ''}` },
      t(row.above ? 'Above by {amount}' : 'Room left {amount}', { amount: formatAmount(row.difference) }),
    ),
  );
}

/** A named group of lines; nothing when it has none. */
function group(title, lines, extra = () => null) {
  if (lines.length === 0) return [];
  return [
    h('tr', { class: 'group-row' }, h('th', { scope: 'rowgroup', colspan: '2' }, title)),
    ...lines.map((line) => h('tr', {}, h('td', { class: 'wrap' }, line.name, extra(line)), amountCell(line.amount))),
  ];
}

function sum(label, value) {
  return h('tr', { class: 'box3-sum' }, h('th', { scope: 'row' }, label), amountCell(value));
}

function details(row) {
  const reason = (line) => h('span', { class: 'badge' }, t(REASONS[line.reason]));
  return h(
    'table',
    { class: 'data-table box3-details' },
    h('caption', { class: 'panel-title' }, t('On 1 January {year}', { year: String(row.year) })),
    h(
      'tbody',
      {},
      ...group(t('Counted'), row.assets),
      ...group(t('Debts'), row.debts),
      sum(t('Debt threshold'), row.threshold),
      sum(t('Debts subtracted'), row.deducted),
      ...group(t('Left out'), row.left_out, reason),
    ),
  );
}

function toggle(year, view) {
  openYear = openYear === year ? null : year;
  render(view);
  $('box3-rows').querySelector(`button[aria-expanded="true"]`)?.focus();
}

function render(view) {
  // The table is for the whole household, so it is hidden while one person is chosen (REQ-8).
  $('box3-panel').hidden = !(view.offered && view.enabled) || selectedPerson() !== null;
  $('box3-empty').hidden = view.years.length > 0;
  $('box3-table').hidden = view.years.length === 0;
  $('box3-rows').replaceChildren(...view.years.map((row) => yearRow(row, view)));
  const open = view.years.find((row) => row.year === openYear);
  $('box3-details').replaceChildren(...(open ? [details(open)] : []));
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
  $('setting-box3').addEventListener('change', save);
  $('setting-box3-partner').addEventListener('change', save);
  document.querySelector('[data-section="net-worth"]').addEventListener('click', () => reloadBox3().catch((error) => showToast(errorText(error))));
}
