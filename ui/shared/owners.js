// The Owners block of the forms of accounts, investment accounts, houses and debts, the Person field of a job,
// and the "Share" tag of a list row (CSD-041 REQ-7, REQ-9, REQ-10). Rust validates and saves the shares; this file
// only lays out the fields, reads what was typed and offers "Split equally" as an input convenience.
import { invoke } from './ipc.js';
import { $, h } from './dom.js';
import { amountForInput, formatLabel } from './format.js';
import { t } from './i18n.js';
import { adults, getPeople, hasSeveralPeople, selectedPerson } from './people.js';

/** What a person owns of nothing and of everything, as canonical share texts. */
const NONE = '0.00';
const ALL = '100.00';

/**
 * The equal shares of `count` people as canonical texts with two decimals. The shares add up to 100.00; the
 * cents that do not divide go one by one to the first people: 33.34, 33.33, 33.33 (CSD-041 AC-7.2).
 */
export function splitEqually(count) {
  if (count <= 0) return [];
  const cents = 10000;
  const each = Math.floor(cents / count);
  const remainder = cents - each * count;
  return Array.from({ length: count }, (_, index) => {
    const share = each + (index < remainder ? 1 : 0);
    return `${Math.floor(share / 100)}.${String(share % 100).padStart(2, '0')}`;
  });
}

/** A share as Rust sent it, always with two decimals ("50" becomes "50.00"). Text only, no arithmetic. */
function twoDecimals(share) {
  const [whole, fraction = ''] = String(share).split('.');
  return `${whole}.${fraction.padEnd(2, '0').slice(0, 2)}`;
}

/** The owner shares of every item of a kind, by item id: `{ <itemId>: [{ person, share }] }`. Empty with one person, where nothing needs them. */
export async function loadOwners(kind) {
  return hasSeveralPeople() ? invoke('get_owners', { kind }) : {};
}

/** The tag "Share 50.00%" of a list row while a person is chosen and owns less than all of the item, else `null` (CSD-041 AC-10.1). */
export function shareTag(owners) {
  const person = selectedPerson();
  if (person === null) return null;
  const share = owners?.find((owner) => owner.person === person)?.share;
  if (share === undefined || Number(share) >= 100) return null;
  return h('span', { class: 'badge share-tag' }, t('Share {share}%', { share: formatLabel(twoDecimals(share)) }));
}

/**
 * The Owners block inside the fieldset `id` of a form: one percentage field per person and the button "Split equally".
 * It is hidden while the project has one person. Returns `{ fill(owners), read(), set(owners), shown }`.
 */
export function createOwnersBlock(id) {
  const box = () => $(id);

  const fieldOf = (person) => box().querySelector(`input[data-person="${person}"]`);

  /** Writes canonical shares into the fields, in the number format of the user. */
  function write(shares) {
    for (const { person, share } of shares) {
      const field = fieldOf(person);
      if (field) field.value = amountForInput(twoDecimals(share));
    }
  }

  function row(person) {
    const fieldId = `${id}-${person.id}`;
    return h(
      'div',
      { class: 'owner-row' },
      h('label', { class: 'owner-name', for: fieldId }, person.name),
      h('input', { type: 'text', id: fieldId, inputmode: 'decimal', autocomplete: 'off', 'data-person': person.id, 'aria-describedby': `${id}-unit` }),
      h('span', { class: 'owner-unit', 'aria-hidden': 'true' }, '%'),
    );
  }

  return {
    /**
     * Draws the block for the project's people. `owners` is `[{ person, share }]` of the item being edited; a new
     * item (`null`) starts with 100.00% for the first adult and nothing for the others (CSD-041 REQ-6).
     */
    fill(owners = null) {
      const people = getPeople();
      box().hidden = !hasSeveralPeople();
      if (!hasSeveralPeople()) {
        box().replaceChildren();
        return;
      }
      const firstAdult = adults()[0]?.id;
      box().replaceChildren(
        h('legend', {}, t('Owners')),
        h('span', { class: 'visually-hidden', id: `${id}-unit` }, t('Share in percent')),
        ...people.map(row),
        h('button', { type: 'button', class: 'btn owners-split', onClick: () => write(people.map((person, index) => ({ person: person.id, share: splitEqually(people.length)[index] }))) }, t('Split equally')),
      );
      write(people.map((person) => ({ person: person.id, share: owners ? (owners.find((owner) => owner.person === person.id)?.share ?? NONE) : person.id === firstAdult ? ALL : NONE })));
    },
    /** Puts shares in the fields, for a debt that follows its house (CSD-041 REQ-8). People missing from `owners` get nothing. */
    set(owners) {
      write(getPeople().map((person) => ({ person: person.id, share: owners.find((owner) => owner.person === person.id)?.share ?? NONE })));
    },
    /** What the form sends as `owners`: one entry per person as typed, or `undefined` while the block is hidden, so nothing changes. */
    read() {
      if (box().hidden) return undefined;
      return getPeople().map((person) => ({ person: person.id, share: fieldOf(person.id)?.value ?? '' }));
    },
    get shown() {
      return !box().hidden;
    },
  };
}

/**
 * The Person field of the job form: a dropdown of the adults, shown while the project has more than one person
 * (CSD-041 REQ-9). Returns `{ fill(owners), read() }`; `read()` gives the one owner with 100.00%, or `undefined`.
 */
export function createPersonField(fieldId, selectId) {
  return {
    /** Lists the adults and chooses the owner of the job being edited, or the first adult for a new job. */
    fill(owners = null) {
      $(fieldId).hidden = !hasSeveralPeople();
      const select = $(selectId);
      select.replaceChildren(...adults().map((person) => h('option', { value: person.id }, person.name)));
      select.value = owners?.[0]?.person ?? adults()[0]?.id ?? '';
    },
    read() {
      if ($(fieldId).hidden) return undefined;
      return [{ person: $(selectId).value, share: amountForInput(ALL) }];
    },
  };
}
