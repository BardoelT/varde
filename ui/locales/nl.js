// The Dutch texts (CSD-022): the English text of the app is the key, the Dutch text the value.
// A code of an error from Rust is written as `code:<CODE>`. One file per area, merged here.
import errors from './nl-errors.js';
import shared from './nl-shared.js';
import staticTexts from './nl-static.js';
import incomeExpenses from './nl-income-expenses.js';
import investmentsBank from './nl-investments-bank.js';
import debtsHouses from './nl-debts-houses.js';
import undo from './nl-undo.js';
import filters from './nl-filters.js';
import transactions from './nl-transactions.js';
import updates from './nl-updates.js';
import quickSearch from './nl-quick-search.js';
import household from './nl-household.js';
import box3 from './nl-box3.js';
import updateSetup from './nl-update-setup.js';
import views from './nl-views.js';

export default {
  ...staticTexts,
  ...shared,
  ...incomeExpenses,
  ...investmentsBank,
  ...debtsHouses,
  ...undo,
  ...filters,
  ...transactions,
  ...updates,
  ...quickSearch,
  ...household,
  ...box3,
  ...updateSetup,
  ...views,
  ...errors,
};
