// Display ACs of CSD-041 (Household): the page, the person filter in the top bar, the Owners block of the forms,
// the Person field of a job, the Share tag and the notes of the pages that stay household level. Rust computes every
// figure and checks every rule; the screens are fed canned answers and the tests check what is shown and sent.
import test from 'node:test';
import assert from 'node:assert/strict';
import { openApp, commandError } from './harness.js';
import { exampleReads, household } from './fixtures.js';

const ME = 'p-me';
const SAM = 'p-sam';
const KIM = 'p-kim';
const CURRENT = 'id-1';

const PEOPLE_ME_SAM = [[ME, 'Me', 'adult'], [SAM, 'Sam', 'adult']];
const PEOPLE_THREE = [[ME, 'Me', 'adult'], [SAM, 'Sam', 'adult'], [KIM, 'Kim', 'child']];

/** The example project with the people `[id, name, role]`; `options` are those of `household()`. */
function readsWith(people, options) {
  const reads = exampleReads();
  reads.get_household = household(people, options);
  return reads;
}

/** `get_owners` for the bank accounts: 50% each for Me and Sam on the current account, all of the others to Me. */
const owners = {
  bank_account: { 'id-1': [{ person: ME, share: '50.00' }, { person: SAM, share: '50.00' }], 'id-2': [{ person: ME, share: '100.00' }], 'id-10': [{ person: ME, share: '100.00' }] },
};
const getOwners = ({ kind }) => owners[kind] ?? {};

const rows = (app, id) => [...app.$(id).children].map((row) => app.text(row));
const options = (select) => [...select.options].map((option) => option.textContent);
const typeShare = async (app, field, text) => {
  field.value = '';
  await app.type(field, text);
};
const ownersFields = (app, id) => [...app.$(id).querySelectorAll('input[data-person]')];

async function openHousehold(app) {
  await app.click(app.item('household'));
}

// ---------------------------------------------------------------- the page (REQ-1 to REQ-5, REQ-12)

test('test_csd041_ac_1_1_a_new_project_lists_one_adult_named_me', async () => {
  const app = await openApp();
  await openHousehold(app);
  assert.deepEqual(rows(app, 'person-list').map((text) => text.replace(/\s+/g, ' ')).length, 1);
  assert.match(rows(app, 'person-list')[0], /^Me\s*Adult/);
  app.close();
});

test('test_csd041_ac_3_2_the_item_household_is_under_the_dashboard', async () => {
  const app = await openApp();
  const nav = [...app.document.querySelector('.sidebar-nav').children].filter((node) => !node.hidden).map((node) => app.text(node));
  assert.deepEqual(nav.slice(0, 3), ['Overview', 'Dashboard', 'Update']);
  assert.equal(app.document.querySelector('#household [role="tablist"]'), null, 'the page has no tabs');
  app.close();
});

test('test_csd041_ac_3_1_the_page_has_no_table_and_names_are_not_hidden_in_discrete_mode', async () => {
  const reads = readsWith(PEOPLE_ME_SAM);
  reads.get_preferences = { ...reads.get_preferences, discrete_mode: true };
  const app = await openApp({ reads });
  await openHousehold(app);
  assert.equal(app.$('household-rows'), null, 'no table of figures on the page');
  assert.match(rows(app, 'person-list')[1], /^Sam/);
  app.close();
});

test('test_csd041_ac_4_1_adding_a_person_sends_name_and_role_and_shows_the_list_again', async () => {
  const added = [];
  const handlers = { add_person: (args) => { added.push(args); return { id: SAM, name: args.name, role: args.role }; } };
  const app = await openApp({ reads: readsWith([[ME, 'Me', 'adult']]), handlers });
  await openHousehold(app);
  await app.click(app.$('person-add'));
  assert.equal(app.$('person-dialog').open, true);
  const form = app.$('person-form');
  await app.type(form.elements.name, 'Kim');
  await app.choose(form.elements.role, 'child');
  const before = app.callsOf('get_household').length;
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(added, [{ name: 'Kim', role: 'child' }]);
  assert.equal(app.$('person-dialog').open, false);
  assert.ok(app.callsOf('get_household').length > before, 'the page is drawn again');
  app.close();
});

test('test_csd041_ac_4_1_editing_a_person_sends_the_id', async () => {
  const sent = [];
  const handlers = { update_person: (args) => { sent.push(args); return { id: SAM, name: args.name, role: args.role }; } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Edit Sam"]'));
  const form = app.$('person-form');
  assert.equal(form.elements.name.value, 'Sam');
  assert.equal(form.elements.role.value, 'adult');
  await app.choose(form.elements.role, 'child');
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(sent, [{ personId: SAM, name: 'Sam', role: 'child' }]);
  app.close();
});

test('test_csd041_ac_4_1_deleting_a_person_asks_first', async () => {
  const handlers = { delete_person: () => null };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Sam"]'));
  assert.equal(app.callsOf('delete_person').length, 0, 'nothing before the confirmation');
  await app.click(app.$('confirm-cancel'));
  assert.equal(app.callsOf('delete_person').length, 0);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Sam"]'));
  await app.click(app.$('confirm-ok'));
  assert.deepEqual(app.callsOf('delete_person').map((call) => call.args), [{ personId: SAM }]);
  app.close();
});

test('test_csd041_ac_1_2_an_eleventh_person_is_refused_with_the_message', async () => {
  const handlers = { add_person: () => { throw commandError('PERSON_LIMIT', 'A household can have at most 10 people.'); } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await openHousehold(app);
  await app.click(app.$('person-add'));
  await app.type(app.$('person-form').elements.name, 'Kim');
  app.$('person-form').requestSubmit();
  await app.settle();
  assert.equal(app.textOf('person-error'), 'A household can have at most 10 people.');
  assert.equal(app.$('person-dialog').open, true, 'the dialog stays open');
  app.close();
});

test('test_csd041_ac_2_1_a_refused_name_shows_the_error_and_marks_the_field', async () => {
  const errors = { '': ['PERSON_NAME_REQUIRED', 'Enter a name.'], alex: ['PERSON_NAME_DUPLICATE', 'A person with this name already exists.'] };
  const handlers = { add_person: ({ name }) => { throw commandError(...errors[name]); } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await openHousehold(app);
  await app.click(app.$('person-add'));
  app.$('person-form').requestSubmit();
  await app.settle();
  assert.equal(app.textOf('person-error'), 'Enter a name.');
  assert.equal(app.$('person-form').elements.name.getAttribute('aria-invalid'), 'true');
  await app.type(app.$('person-form').elements.name, 'alex');
  app.$('person-form').requestSubmit();
  await app.settle();
  assert.equal(app.textOf('person-error'), 'A person with this name already exists.');
  app.close();
});

test('test_csd041_ac_5_1_a_person_who_owns_something_is_not_deleted_and_the_message_names_what', async () => {
  const items = { [SAM]: [{ kind: 'bank_account', id: CURRENT, name: 'Example Joint Account' }] };
  const handlers = { delete_person: () => { throw commandError('PERSON_HAS_ITEMS', 'This person still owns accounts, houses, debts or jobs. Move them first.'); } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM, { items }), handlers });
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Sam"]'));
  await app.click(app.$('confirm-ok'));
  assert.equal(app.textOf('toast'), 'Sam still owns: Example Joint Account. Move it first.');
  assert.match(rows(app, 'person-list')[1], /^Sam/, 'Sam is still listed');
  app.close();
});

test('test_csd041_ac_5_1_more_than_five_items_are_named_up_to_five_and_counted', async () => {
  const items = { [SAM]: ['A', 'B', 'C', 'D', 'E', 'F', 'G'].map((letter) => ({ kind: 'bank_account', id: letter, name: `Example ${letter}` })) };
  const handlers = { delete_person: () => { throw commandError('PERSON_HAS_ITEMS', 'x'); } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM, { items }), handlers });
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Sam"]'));
  await app.click(app.$('confirm-ok'));
  assert.equal(app.textOf('toast'), 'Sam still owns: Example A, Example B, Example C, Example D, Example E and 2 more. Move them first.');
  app.close();
});

test('test_csd041_ac_5_2_the_last_adult_is_not_deleted_and_the_message_says_why', async () => {
  const handlers = { delete_person: () => { throw commandError('LAST_ADULT', 'A household needs at least one adult.'); } };
  const app = await openApp({ reads: readsWith([[ME, 'Me', 'adult'], [KIM, 'Kim', 'child']]), handlers });
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Me"]'));
  await app.click(app.$('confirm-ok'));
  assert.equal(app.textOf('toast'), 'A household needs at least one adult.');
  assert.match(rows(app, 'person-list')[0], /^Me/);
  app.close();
});

// ---------------------------------------------------------------- the person filter (REQ-10, REQ-11, CSD-024 REQ-17)

const selector = (app) => app.$('person-select');

test('test_csd024_ac_17_1_the_selector_lists_household_and_each_person', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM) });
  assert.equal(app.isShown(app.$('person-filter')), true);
  assert.deepEqual(options(selector(app)), ['Household', 'Me', 'Sam']);
  assert.equal(selector(app).value, '', 'Household is selected');
  assert.ok(selector(app).getAttribute('aria-label'), 'the selector is labelled');
  app.close();
});

test('test_csd024_ac_17_2_one_person_means_no_selector', async () => {
  const app = await openApp();
  assert.equal(app.isShown(app.$('person-filter')), false);
  app.close();
});

test('test_csd041_ac_10_1_a_chosen_person_is_sent_to_the_reads_of_the_pages_and_not_to_the_others', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers: { get_owners: getOwners } });
  await app.choose(selector(app), SAM);
  const lastPerson = (command) => app.callsOf(command).at(-1).args?.person;
  assert.equal(lastPerson('get_dashboard'), SAM);
  assert.equal(lastPerson('list_bank_accounts'), SAM);
  assert.equal(lastPerson('list_jobs'), SAM);
  assert.equal(lastPerson('list_houses'), SAM);
  for (const command of ['list_expenses', 'list_transactions', 'get_transactions_overview', 'get_household']) {
    assert.ok(app.callsOf(command).every((call) => !call.args?.person), `${command} stays household level`);
  }
  await app.choose(selector(app), '');
  assert.equal(app.callsOf('get_dashboard').at(-1).args?.person, undefined, 'Household sends no person');
  app.close();
});

test('test_csd041_ac_10_1_a_share_below_100_shows_the_tag_on_the_row', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers: { get_owners: getOwners } });
  await app.click(app.item('bank'));
  assert.equal(app.document.querySelector('#bank-account-list .share-tag'), null, 'no tag for the household');
  await app.choose(selector(app), ME);
  const tagged = [...app.document.querySelectorAll('#bank-account-list .job-row')].map((row) => [app.text(row.querySelector('.job-name')), row.querySelector('.share-tag')?.textContent ?? null]);
  assert.deepEqual(tagged, [['Example Current Account', 'Share 50.00%'], ['Example Old Bank', null], ['Example Savings', null]]);
  app.close();
});

test('test_csd041_ac_10_3_the_choice_is_not_kept_when_a_project_is_opened', async () => {
  const handlers = { get_owners: getOwners, project_open: { done: true, status: { has_path: true, unsaved_changes: false } } };
  const reads = readsWith(PEOPLE_ME_SAM);
  const app = await openApp({ reads, handlers: { ...handlers, open_project: handlers.project_open } });
  await app.choose(selector(app), SAM);
  assert.equal(selector(app).value, SAM);
  await app.emit('menu-action', 'project-open');
  assert.equal(selector(app).value, '', 'Household is selected again');
  assert.equal(app.callsOf('get_dashboard').at(-1).args?.person, undefined);
  app.close();
});

test('test_csd041_ac_10_3_a_person_who_is_gone_leaves_the_filter', async () => {
  let people = PEOPLE_ME_SAM;
  const reads = readsWith(people);
  const app = await openApp({ reads, handlers: { get_household: () => household(people), delete_person: () => null } });
  await app.choose(selector(app), SAM);
  people = [[ME, 'Me', 'adult']];
  await openHousehold(app);
  await app.click(app.document.querySelector('#person-list [aria-label="Delete Sam"]'));
  await app.click(app.$('confirm-ok'));
  assert.equal(app.isShown(app.$('person-filter')), false, 'one person left, no selector');
  assert.equal(app.callsOf('get_dashboard').at(-1).args?.person, undefined);
  app.close();
});

test('test_csd041_ac_11_1_expenses_and_transactions_disable_the_selector_with_the_note_in_a_tooltip', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers: { get_owners: getOwners } });
  await app.choose(selector(app), SAM);
  assert.equal(selector(app).disabled, false);
  assert.equal(app.$('person-filter').title, '');
  for (const page of ['expenses', 'transactions']) {
    await app.click(app.item(page));
    assert.equal(selector(app).disabled, true, `${page}: disabled`);
    assert.equal(app.$('person-filter').title, 'Expenses are shared by the household.');
    assert.equal(selector(app).title, 'Expenses are shared by the household.');
  }
  await app.click(app.item('bank'));
  assert.equal(selector(app).disabled, false, 'enabled again on the other pages');
  assert.equal(app.$('person-filter').title, '');
  app.close();
});

test('test_csd041_ac_11_1_ratios_that_need_expenses_say_they_are_not_available_for_one_person', async () => {
  const reads = readsWith(PEOPLE_ME_SAM);
  const ratios = (person) => ({ years: reads.get_ratios.years, ...(person ? { expenses_unavailable: true } : {}) });
  const app = await openApp({ reads, handlers: { get_ratios: ({ person }) => ratios(person) } });
  await app.click(app.item('ratios'));
  assert.doesNotMatch(app.textOf('ratios-rows'), /Not available for one person/);
  await app.choose(selector(app), ME);
  const rowsText = [...app.$('ratios-rows').querySelectorAll('tr')].map((row) => app.text(row));
  const disposable = rowsText.filter((text) => text.startsWith('Disposable income') || text.startsWith('Percentage of disposable income'));
  assert.equal(disposable.length, 2);
  for (const text of disposable) assert.match(text, /Not available for one person/);
  const wealth = rowsText.find((text) => text.startsWith('Total income'));
  assert.doesNotMatch(wealth, /Not available/);
  app.close();
});

// ---------------------------------------------------------------- the Owners block (REQ-6 to REQ-9)

async function openBankForm(app) {
  await app.click(app.item('bank'));
  await app.click(app.$('bank-account-add'));
}

test('test_csd041_ac_7_3_one_person_means_no_owners_block_and_no_owners_are_sent', async () => {
  const created = [];
  const app = await openApp({ handlers: { create_bank_account: (args) => { created.push(args); return {}; } } });
  await openBankForm(app);
  assert.equal(app.isShown(app.$('bank-account-owners')), false);
  await app.type(app.$('bank-account-form').elements.name, 'Example Account');
  app.$('bank-account-form').requestSubmit();
  await app.settle();
  assert.equal(created.length, 1);
  assert.equal('owners' in created[0] && created[0].owners !== undefined, false, 'owners stay out of the call');
  app.close();
});

test('test_csd041_ac_7_1_the_block_lists_every_person_and_a_new_item_starts_with_the_first_adult', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_THREE), handlers: { get_owners: getOwners } });
  await openBankForm(app);
  assert.equal(app.isShown(app.$('bank-account-owners')), true);
  assert.equal(app.text(app.$('bank-account-owners').querySelector('legend')), 'Owners');
  const fields = ownersFields(app, 'bank-account-owners');
  assert.deepEqual(fields.map((field) => app.document.querySelector(`label[for="${field.id}"]`).textContent), ['Me', 'Sam', 'Kim']);
  assert.deepEqual(fields.map((field) => field.value), ['100.00', '0.00', '0.00']);
  app.close();
});

test('test_csd041_ac_7_2_split_equally_gives_33_34_33_33_33_33', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_THREE), handlers: { get_owners: getOwners } });
  await openBankForm(app);
  const split = [...app.$('bank-account-owners').querySelectorAll('button')].find((button) => app.text(button) === 'Split equally');
  await app.click(split);
  assert.deepEqual(ownersFields(app, 'bank-account-owners').map((field) => field.value), ['33.34', '33.33', '33.33']);
  app.close();
});

test('test_csd041_ac_7_2_split_equally_is_written_in_the_number_format_of_the_user', async () => {
  const reads = readsWith(PEOPLE_THREE);
  reads.get_preferences = { ...reads.get_preferences, number_format: 'comma_point' };
  const app = await openApp({ reads, handlers: { get_owners: getOwners } });
  await openBankForm(app);
  await app.click([...app.$('bank-account-owners').querySelectorAll('button')].find((button) => app.text(button) === 'Split equally'));
  assert.deepEqual(ownersFields(app, 'bank-account-owners').map((field) => field.value), ['33,34', '33,33', '33,33']);
  app.close();
});

test('test_csd041_ac_7_1_the_typed_shares_are_sent_and_a_refusal_is_shown_in_the_form', async () => {
  const sent = [];
  const handlers = {
    get_owners: getOwners,
    create_bank_account: (args) => {
      sent.push(args);
      throw commandError('SHARES_INVALID', 'The shares must add up to 100.00%.');
    },
  };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await openBankForm(app);
  const [me, sam] = ownersFields(app, 'bank-account-owners');
  await typeShare(app, me, '60.00');
  await typeShare(app, sam, '30.00');
  await app.type(app.$('bank-account-form').elements.name, 'Example Account');
  app.$('bank-account-form').requestSubmit();
  await app.settle();
  assert.deepEqual(sent[0].owners, [{ person: ME, share: '60.00' }, { person: SAM, share: '30.00' }]);
  assert.equal(app.textOf('bank-account-error'), 'The shares must add up to 100.00%.');
  assert.equal(app.$('bank-account-dialog').open, true, 'nothing is saved and the form stays open');
  app.close();
});

test('test_csd041_ac_7_1_editing_an_item_shows_its_shares', async () => {
  const sent = [];
  const handlers = { get_owners: getOwners, update_bank_account: (args) => { sent.push(args); return {}; } };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await app.click(app.item('bank'));
  await app.click(app.document.querySelector('#bank-account-list [aria-label="Edit Example Current Account"]'));
  assert.deepEqual(ownersFields(app, 'bank-account-owners').map((field) => field.value), ['50.00', '50.00']);
  app.$('bank-account-form').requestSubmit();
  await app.settle();
  assert.deepEqual(sent[0].owners, [{ person: ME, share: '50.00' }, { person: SAM, share: '50.00' }]);
  app.close();
});

test('test_csd041_ac_7_1_the_block_is_in_the_forms_of_investments_houses_and_debts', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers: { get_owners: getOwners } });
  for (const [page, add, block] of [['investments', 'account-add', 'account-owners'], ['houses', 'house-add', 'house-owners'], ['debts', 'debt-add', 'debt-owners']]) {
    await app.click(app.item(page));
    await app.click(app.$(add));
    assert.equal(app.isShown(app.$(block)), true, `${page}: the Owners block is shown`);
    assert.equal(ownersFields(app, block).length, 2);
    await app.escape(app.$(add === 'account-add' ? 'account-dialog' : add.replace('-add', '-dialog')));
  }
  app.close();
});

test('test_csd041_ac_8_1_a_debt_linked_to_a_house_takes_the_shares_of_the_house', async () => {
  const houseOwners = { 'id-6': [{ person: ME, share: '70.00' }, { person: SAM, share: '30.00' }] };
  const handlers = { get_owners: ({ kind }) => (kind === 'house' ? houseOwners : {}) };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await app.click(app.item('debts'));
  await app.click(app.$('debt-add'));
  const form = app.$('debt-form');
  await app.choose(form.elements.category, 'Mortgage');
  await app.choose(form.elements.house_id, 'id-6');
  const fields = ownersFields(app, 'debt-owners');
  assert.deepEqual(fields.map((field) => field.value), ['70.00', '30.00']);
  await typeShare(app, fields[0], '60.00');
  assert.equal(fields[0].value, '60.00', 'the shares stay editable');
  app.close();
});

test('test_csd041_ac_9_1_the_field_person_of_a_job_lists_the_adults_only', async () => {
  const app = await openApp({ reads: readsWith(PEOPLE_THREE), handlers: { get_owners: getOwners } });
  await app.click(app.item('income'));
  await app.click(app.$('job-add'));
  assert.equal(app.isShown(app.$('job-person-field')), true);
  assert.deepEqual(options(app.$('job-form').elements.owner), ['Me', 'Sam']);
  app.close();
});

test('test_csd041_ac_9_1_a_job_is_sent_with_exactly_one_owner', async () => {
  const created = [];
  const handlers = { get_owners: getOwners, create_job: (args) => { created.push(args); return {}; } };
  const app = await openApp({ reads: readsWith(PEOPLE_THREE), handlers });
  await app.click(app.item('income'));
  await app.click(app.$('job-add'));
  const form = app.$('job-form');
  await app.choose(form.elements.owner, SAM);
  await app.type(form.elements.employer, 'Example Employer');
  await app.type(form.elements.start_date, '01032024');
  form.requestSubmit();
  await app.settle();
  assert.deepEqual(created[0].owners, [{ person: SAM, share: '100.00' }]);
  app.close();
});

test('test_csd041_ac_9_1_with_one_person_a_job_has_no_person_field', async () => {
  const app = await openApp();
  await app.click(app.item('income'));
  await app.click(app.$('job-add'));
  assert.equal(app.isShown(app.$('job-person-field')), false);
  app.close();
});

test('test_csd041_ac_9_1_editing_a_job_shows_its_owner', async () => {
  const jobOwners = Object.fromEntries(exampleReads().list_jobs.map((job) => [job.id, [{ person: SAM, share: '100.00' }]]));
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers: { get_owners: ({ kind }) => (kind === 'job' ? jobOwners : {}) } });
  await app.click(app.item('income'));
  await app.click(app.document.querySelector('#job-list [aria-label="Edit Example Employer"]'));
  assert.equal(app.$('job-form').elements.owner.value, SAM);
  app.close();
});

// ---------------------------------------------------------------- search (REQ-16)

test('test_csd041_ac_16_1_a_person_found_by_name_opens_the_household_with_the_person_marked', async () => {
  const person = { kind: 'person', id: SAM, name: 'Sam', detail: 'Adult', detail_is_label: true, status: null };
  const handlers = { search: ({ query }) => (query === 'sam' ? { groups: [{ kind: 'person', total: 1, results: [person] }] } : { groups: [] }) };
  const app = await openApp({ reads: readsWith(PEOPLE_ME_SAM), handlers });
  await app.emit('menu-action', 'open-quick-search');
  await app.type(app.$('quick-search-input'), 'sam');
  await new Promise((resolve) => setTimeout(resolve, 200));
  await app.settle();
  const option = app.document.querySelector('#quick-search-results .quick-search-option');
  assert.match(app.text(option), /Sam\s*Adult\s*Person/);
  await app.click(option);
  assert.equal(app.isShown(app.$('household')), true, 'the page Household is open');
  assert.equal(app.$('quick-search-dialog').open, false);
  const row = app.document.querySelector('#person-list [data-reveal="person:p-sam"]');
  assert.ok(row.classList.contains('reveal-highlight'), 'the person is highlighted');
  app.close();
});

// ---------------------------------------------------------------- Dutch (CSD-022)

test('test_csd041_dutch_texts_of_the_page_the_selector_and_the_errors', async () => {
  const reads = readsWith(PEOPLE_ME_SAM);
  reads.get_preferences = { ...reads.get_preferences, language: 'nl' };
  const handlers = { delete_person: () => { throw commandError('LAST_ADULT', 'A household needs at least one adult.'); } };
  const app = await openApp({ reads, handlers });
  assert.deepEqual(options(selector(app)), ['Huishouden', 'Me', 'Sam'], 'names are not translated');
  await openHousehold(app);
  assert.equal(app.textOf('household-title'), 'Huishouden');
  assert.match(rows(app, 'person-list')[0], /^Me\s*Volwassene/);
  await app.click(app.document.querySelector('#person-list [aria-label="Verwijder Me"]') ?? app.document.querySelector('#person-list .icon-btn.danger'));
  await app.click(app.$('confirm-ok'));
  assert.equal(app.textOf('toast'), 'Een huishouden heeft minstens één volwassene nodig.');
  app.close();
});
