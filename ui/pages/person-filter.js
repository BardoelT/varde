// The person filter in the top bar (CSD-024 REQ-17, CSD-041 REQ-10, REQ-11): a selector with "Household" and each
// person, shown while the project has more than one person. The choice is kept in memory only (`shared/people.js`);
// the read commands get it through `shared/ipc.js`. On Expenses and Transactions the selector is disabled, with the note in a tooltip.
import { $, h } from '../shared/dom.js';
import { t } from '../shared/i18n.js';
import { getPeople, hasSeveralPeople, selectedPerson, selectPerson } from '../shared/people.js';

/** The pages that stay household level, by section id (CSD-041 REQ-11). */
const HOUSEHOLD_PAGES = ['expenses', 'transactions'];

/** Whether the page shown now ignores the filter. */
const onHouseholdPage = () => HOUSEHOLD_PAGES.some((id) => $(id).classList.contains('active'));

/** Disables the selector, and shows the note, while a household level page is shown. */
function syncDisabled() {
  const disabled = onHouseholdPage();
  $('person-select').disabled = disabled;
  // The note sits in a tooltip on the wrapper, as a disabled select shows none of its own.
  const note = disabled ? t('Expenses are shared by the household.') : '';
  for (const id of ['person-filter', 'person-select']) {
    if (note) $(id).title = note;
    else $(id).removeAttribute('title');
  }
}

/** Draws the selector for the people of the project: hidden for one person, else "Household" and each person. */
export function renderPersonFilter() {
  $('person-filter').hidden = !hasSeveralPeople();
  $('person-select').replaceChildren(
    h('option', { value: '' }, t('Household')),
    ...getPeople().map((person) => h('option', { value: person.id }, person.name)),
  );
  $('person-select').value = selectedPerson() ?? '';
  syncDisabled();
}

/** Goes back to the household, as a project that was just opened does (CSD-041 REQ-10). */
export function resetPersonFilter() {
  selectPerson(null);
  renderPersonFilter();
}

/** `onChange` runs after the user chose another person, to draw the pages again. */
export function initPersonFilter({ onChange }) {
  $('person-select').addEventListener('change', () => {
    selectPerson($('person-select').value);
    onChange();
  });
  new MutationObserver(syncDisabled).observe($('main-content'), { subtree: true, attributes: true, attributeFilter: ['class'] });
}
