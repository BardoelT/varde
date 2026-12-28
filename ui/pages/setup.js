// Setup (CSD-042): the first steps of a new project. Its item in the left pane appears when a project
// with no data is started or opened, and stays until the user finishes. Each step opens the same dialog
// as the page of its area; this file only lists what is there.
import { invoke, errorText } from '../shared/ipc.js';
import { $, h, showToast } from '../shared/dom.js';
import { t } from '../shared/i18n.js';
import { openPage } from '../shared/reveal.js';

/** The steps in order: the key of its list in `load`, title, explanation and the button that opens the add dialog. */
const STEPS = [
  { key: 'people', title: 'People', text: 'Who is in your household? Add the others to see figures per person.', action: 'Add person', button: 'person-add' },
  { key: 'jobs', title: 'Jobs', text: 'Your jobs, to keep track of paychecks.', action: 'Add job', button: 'job-add' },
  { key: 'bank', title: 'Bank accounts', text: 'Accounts whose balance counts towards your net worth.', action: 'Add account', button: 'bank-account-add' },
  { key: 'investments', title: 'Investments', text: 'Investment and pension accounts.', action: 'Add account', button: 'account-add' },
  { key: 'houses', title: 'Houses', text: 'Houses you own, with what you paid.', action: 'Add house', button: 'house-add' },
  { key: 'debts', title: 'Debts', text: 'Mortgage, loans and study debt.', action: 'Add debt', button: 'debt-add' },
  { key: 'transactions', title: 'Transaction accounts', text: 'Accounts to import bank transactions into, for spending and budgets.', action: 'Add account', button: 'transaction-account-add' },
];

const isOpen = () => $('setup').classList.contains('active');

/** The names per step, and whether the project has a file. */
async function load() {
  const whole = { person: null };
  const [household, jobs, bank, investments, houses, debts, transactions, expenses, status] = await Promise.all([
    invoke('get_household'),
    invoke('list_jobs', whole),
    invoke('list_bank_accounts', whole),
    invoke('list_investment_accounts', whole),
    invoke('list_houses', whole),
    invoke('list_debts', whole),
    invoke('get_transactions_overview'),
    invoke('list_expenses'),
    invoke('project_status'),
  ]);
  const names = (items, field = 'name') => items.map((item) => item[field]);
  return {
    lists: {
      people: names(household.people),
      jobs: names(jobs, 'employer'),
      bank: names(bank.accounts),
      investments: names(investments.accounts),
      houses: names(houses.houses),
      debts: names(debts.debts),
      transactions: names(transactions.accounts),
    },
    expenses: expenses.expenses.length,
    hasPath: status.has_path,
  };
}

/** Every project has one person, so only a second one counts as data. */
const isEmpty = ({ lists, expenses }) =>
  expenses === 0 && Object.entries(lists).every(([key, names]) => names.length <= (key === 'people' ? 1 : 0));

function step(number, { title, text, done, buttons }) {
  return h(
    'li',
    { class: `panel setup-step${done ? ' done' : ''}` },
    h('span', { class: 'setup-number', 'aria-hidden': 'true' }, done ? '✓' : String(number)),
    h('div', { class: 'setup-body' }, h('h2', { class: 'setup-title' }, title), ...text),
    h('div', { class: 'setup-actions' }, ...buttons),
  );
}

const button = (label, onClick, primary = false) => h('button', { type: 'button', class: `btn${primary ? ' primary' : ''}`, onClick }, label);

function draw({ lists, hasPath }) {
  const steps = STEPS.map(({ key, title, text, action, button: target }) => ({
    title: t(title),
    text: [h('p', {}, t(text)), lists[key].length > 0 ? h('p', { class: 'setup-added' }, lists[key].join(', ')) : null],
    done: lists[key].length > (key === 'people' ? 1 : 0),
    buttons: [button(t(action), () => $(target).click())],
  }));
  steps.push({
    title: t('Save your project'),
    text: [h('p', {}, t('Nothing is written until you save the project to a file.'))],
    done: hasPath,
    buttons: [
      button(t('Save project'), async () => {
        try {
          await invoke('save_project');
          await reloadSetup();
        } catch (error) {
          showToast(errorText(error));
        }
      }),
    ],
  });
  steps.push({
    title: t('This month'),
    text: [h('p', {}, t('Fill in the balances and values of this month.'))],
    done: false,
    buttons: [button(t('Go to Update'), () => openPage('update'), true)],
  });
  $('setup-steps').replaceChildren(...steps.map((content, index) => step(index + 1, content)));
}

async function reloadSetup() {
  draw(await load());
}

export async function reloadSetupIfOpen() {
  if (isOpen()) await reloadSetup();
}

/** For a project that was just started or opened: shows Setup while it holds nothing, else hides it. */
export async function startSetup() {
  const data = await load();
  const empty = isEmpty(data);
  $('nav-setup').hidden = !empty;
  if (empty) {
    draw(data);
    openPage('setup');
  } else if (isOpen()) {
    openPage('dashboard');
  }
}

export function initSetup() {
  const reload = () => reloadSetupIfOpen().catch((error) => showToast(errorText(error)));
  $('nav-setup').addEventListener('click', reload);
  // The dialogs of the steps have saved by the time they close (`close` does not bubble, so it is captured).
  document.addEventListener('close', reload, true);
  $('setup-finish').addEventListener('click', () => {
    $('nav-setup').hidden = true;
    openPage('dashboard');
  });
}
