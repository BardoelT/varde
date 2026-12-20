// The page Household: the people of the project (CSD-041 REQ-4, REQ-5). Rust checks every rule; this file lists them and builds the message of a blocked delete.
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, confirmAction, showToast, submitOnce } from '../shared/dom.js';
import { t } from '../shared/i18n.js';
import { openDialog, saveDialog } from '../shared/crud.js';
import { accountRow } from '../shared/list-rows.js';
import { revealKey } from '../shared/reveal.js';
import { setPeople } from '../shared/people.js';
import { renderPersonFilter } from './person-filter.js';

/** How many items a blocked delete names before it says how many more there are (CSD-041 REQ-5). */
const NAMED_ITEMS = 5;

let household = { people: [], household: null, max_people: 10 };
let editingPerson = null;
let onChanged = async () => {};

const roleName = (role) => (role === 'child' ? t('Child') : t('Adult'));

// ---- Rendering ----

function renderPeople() {
  $('person-list').replaceChildren(
    ...household.people.map((person) =>
      accountRow({
        name: person.name,
        reveal: revealKey('person', person.id),
        meta: roleName(person.role),
        edit: { label: t('Edit {name}', { name: person.name }), onClick: () => openPersonDialog(person) },
        remove: { label: t('Delete {name}', { name: person.name }), onClick: () => deletePerson(person) },
      }),
    ),
  );
}

/** Loads the people and their figures from Rust and shows them, and tells the person filter who there is. */
export async function reloadHousehold() {
  household = await invoke('get_household');
  setPeople(household.people.map(({ id, name, role }) => ({ id, name, role })));
  renderPeople();
  renderPersonFilter();
}

// ---- Dialog ----

function openPersonDialog(person) {
  editingPerson = person;
  openDialog({
    dialog: 'person-dialog',
    form: 'person-form',
    error: 'person-error',
    title: 'person-dialog-title',
    titleText: person ? t('Edit person') : t('Add person'),
    focus: 'name',
    fill(form) {
      if (!person) return;
      form.elements.name.value = person.name;
      form.elements.role.value = person.role;
    },
  });
}

function submitPerson() {
  const form = $('person-form');
  const name = form.elements.name.value;
  const role = form.elements.role.value;
  return saveDialog({
    dialog: 'person-dialog',
    error: 'person-error',
    changed: onChanged,
    save: () => (editingPerson ? invoke('update_person', { personId: editingPerson.id, name, role }) : invoke('add_person', { name, role })),
  });
}

// ---- Delete ----

/** "Sam still owns: A, B. Move it first." for a person who owns something, from the items Rust listed (CSD-041 AC-5.1). */
export function stillOwns(person) {
  const names = person.items.map((item) => item.name);
  const shown = names.slice(0, NAMED_ITEMS).join(', ');
  const rest = names.length - NAMED_ITEMS;
  if (rest > 0) return t('{name} still owns: {items} and {count} more. Move them first.', { name: person.name, items: shown, count: rest });
  return names.length === 1
    ? t('{name} still owns: {items}. Move it first.', { name: person.name, items: shown })
    : t('{name} still owns: {items}. Move them first.', { name: person.name, items: shown });
}

async function deletePerson(person) {
  const confirmed = await confirmAction({
    title: t('Delete {name}?', { name: person.name }),
    message: t('This person will be removed from the household.'),
    confirmLabel: t('Delete person'),
    danger: true,
  });
  if (!confirmed) return;
  try {
    await invoke('delete_person', { personId: person.id });
    await onChanged();
  } catch (error) {
    showToast(error?.code === 'PERSON_HAS_ITEMS' && person.items.length > 0 ? stillOwns(person) : errorText(error));
  }
}

export function initHousehold({ onChanged: callback }) {
  onChanged = callback;
  $('person-add').addEventListener('click', () => openPersonDialog(null));
  submitOnce($('person-form'), submitPerson);
}
