// The people of the project and the person filter (CSD-041). Rust holds the people; this file keeps what
// the last `get_household` said, and the choice in the top bar. The choice lives in memory only: it is not
// saved in the project file and is reset whenever a project is opened (CSD-041 REQ-10).
// It imports nothing, so `ipc.js` can read the choice and add it to the read commands.

let people = [];
let selected = null;

/** The people as the page Household last loaded them: `[{ id, name, role }]`, adults and children. */
export const getPeople = () => people;

/** Replaces the people. A choice that is no longer a person of the project goes back to the household. */
export function setPeople(list) {
  people = list;
  if (selected !== null && !people.some((person) => person.id === selected)) selected = null;
}

/** Whether the person filter, the Owners block and the Person field of a job are shown (CSD-041 REQ-7, REQ-9, REQ-10). */
export const hasSeveralPeople = () => people.length > 1;

/** The people who can earn: adults only (CSD-041 REQ-9). */
export const adults = () => people.filter((person) => person.role === 'adult');

/** The id of the person chosen in the top bar, or `null` for the whole household. */
export const selectedPerson = () => selected;

/** Chooses a person by id, or the household with `null`. */
export function selectPerson(id) {
  selected = id || null;
}

/** The person chosen in the top bar as `{ id, name, role }`, or `null` for the household. */
export const selectedPersonRecord = () => people.find((person) => person.id === selected) ?? null;

/** The name of a person, for a label; an unknown id gives an empty text. */
export const personName = (id) => people.find((person) => person.id === id)?.name ?? '';
