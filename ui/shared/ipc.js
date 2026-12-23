// The bridge to the Rust backend: command calls, events and error text.
// The frontend only displays what Rust returns; it computes no figures.

import { errorMessage } from './i18n.js';
import { selectedPerson } from './people.js';

const tauri = window.__TAURI__;

/**
 * The reads that show the figures of one person while the person filter is set (CSD-041 REQ-10). Expenses and
 * transactions are not in it: they stay household level (REQ-11).
 */
const PERSON_READS = new Set([
  'get_dashboard', 'get_net_worth_insights', 'get_ratios',
  'list_bank_accounts', 'list_bank_entries', 'yearly_bank_totals', 'get_bank_insights',
  'list_investment_accounts', 'list_investment_statements', 'yearly_investment_totals', 'get_investment_insights',
  'list_houses', 'list_house_valuations', 'yearly_house_values', 'get_house_insights',
  'list_debts', 'list_debt_statements', 'yearly_debt_totals', 'get_debt_insights',
  'list_jobs', 'list_entries', 'list_pension_savings', 'yearly_totals', 'get_income_insights',
]);

/**
 * Calls a command of the backend. A read of the person filter gets the chosen person as `person`, unless the
 * caller sets `person` itself (`null` asks for the whole household).
 */
export function invoke(command, args) {
  const person = selectedPerson();
  if (person !== null && PERSON_READS.has(command) && !(args && 'person' in args)) {
    return tauri.core.invoke(command, { ...args, person });
  }
  return tauri.core.invoke(command, args);
}

// The handlers of this page by event name, so the page can also deliver an event to itself.
const localListeners = new Map();

export function listen(eventName, handler) {
  if (!localListeners.has(eventName)) localListeners.set(eventName, []);
  localListeners.get(eventName).push(handler);
  return tauri.event.listen(eventName, handler);
}

/** Delivers an event to this page's own listeners, as if Rust had sent it. Nothing leaves the page. */
export function emitLocal(eventName, payload) {
  for (const handler of localListeners.get(eventName) ?? []) handler({ event: eventName, payload });
}

/** Safe, user-facing text of an error returned by a command, in the chosen language (CSD-022 REQ-7). */
export function errorText(error) {
  return errorMessage(error);
}
