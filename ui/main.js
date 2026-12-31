// Entry point: wires the project controls, the household and its person filter, the income, investments, bank accounts, houses, debts, expenses and transactions views (each with an insights chart), the net worth chart, the ratios table, the settings and the dashboard.
import { emitLocal, errorText, listen } from './shared/ipc.js';
import { windowsShortcutId } from './shared/platform.js';
import { showToast } from './shared/dom.js';
import { initViews, resetViews } from './shared/views.js';
import { initPageHeader } from './shared/page-header.js';
import { collectStaticTexts, onLanguageChange } from './shared/i18n.js';
import { onNumberFormatChange } from './shared/number-format.js';
import { onDiscreteModeChange } from './shared/discrete-mode.js';
import './shared/hidden-amounts.js';
import { initDateMasks } from './shared/date-mask.js';
import { resetAllFilters } from './shared/statement-filter.js';
import { resetActiveOnly } from './shared/active-only.js';
import { initProject, refreshProjectStatus } from './pages/project.js';
import { closeQuickSearch, initQuickSearch, toggleQuickSearch } from './pages/quick-search.js';
import { initIncomeOverview, reloadIncomeOverview } from './pages/income-overview.js';
import { initCharts, resetCharts } from './pages/charts.js';
import { initIncomeInsights, openIncomeInsights, reloadIncomeInsightsIfOpen } from './pages/income-insights.js';
import { initInvestmentsInsights, reloadInvestmentsInsightsIfOpen } from './pages/investments-insights.js';
import { initInvestmentsOverview, reloadInvestmentsOverview } from './pages/investments-overview.js';
import { initBankInsights, reloadBankInsightsIfOpen } from './pages/bank-insights.js';
import { initBankOverview, reloadBankOverview } from './pages/bank-overview.js';
import { initHousesInsights, reloadHousesInsightsIfOpen } from './pages/houses-insights.js';
import { initHousesOverview, reloadHousesOverview } from './pages/houses-overview.js';
import { initDebtsInsights, reloadDebtsInsightsIfOpen } from './pages/debts-insights.js';
import { initDebtsOverview, reloadDebtsOverview } from './pages/debts-overview.js';
import { initExpensesInsights, reloadExpensesInsightsIfOpen } from './pages/expenses-insights.js';
import { initExpensesOverview, reloadExpensesOverview } from './pages/expenses-overview.js';
import { initTransactionsOverview, reloadTransactionsOverview, resetTransactionsManualFilter } from './pages/transactions-overview.js';
import { initTransactionsInsights, reloadTransactionsInsightsIfOpen } from './pages/transactions-insights.js';
import { initTransactionsBudgets, reloadBudgets, reloadBudgetsIfOpen, resetBudgets } from './pages/transactions-budgets.js';
import { initSettings, loadPreferences, reloadSettings, toggleDiscreteMode } from './pages/settings.js';
import { initUpdates } from './pages/settings-updates.js';
import { reloadDashboard } from './pages/dashboard.js';
import { initHousehold, reloadHousehold } from './pages/household.js';
import { initPersonFilter, resetPersonFilter } from './pages/person-filter.js';
import { initNetWorth, reloadNetWorthIfOpen } from './pages/net-worth.js';
import { initBox3, reloadBox3 } from './pages/box3.js';
import { initRatios, reloadRatiosIfOpen } from './pages/ratios.js';
import { initUpdate, reloadUpdateIfOpen, resetUpdate } from './pages/update.js';
import { initSetup, reloadSetupIfOpen, startSetup } from './pages/setup.js';

async function refreshStatusAndSettings() {
  await refreshProjectStatus();
  await reloadSettings();
}

/** Runs every reload at once and waits for all of them. Resolves to the failures, so one failing page stops no other. */
async function reloadAll(reloads) {
  const results = await Promise.allSettled(reloads.map((reload) => reload()));
  return results.filter((result) => result.status === 'rejected').map((result) => result.reason);
}

/** Shows what failed in the toast, each safe message once. A failing page never stops the others. */
async function reportFailures(failures) {
  const messages = [...new Set((await failures).map((error) => errorText(error)))];
  if (messages.length > 0) showToast(messages.join(' '));
}

async function start() {
  // The texts of the page are noted before any project data is written into it (CSD-022 CON-3).
  collectStaticTexts();

  // The theme comes first: the page stays hidden until it is applied (CSD-008 REQ-6).
  // If it cannot be loaded the app still starts, with the theme macOS gives it.
  try {
    await loadPreferences();
  } catch (error) {
    showToast(errorText(error));
  } finally {
    document.documentElement.classList.add('theme-ready');
  }

  initDateMasks();
  initPageHeader();

  document.querySelectorAll('dialog [data-cancel]').forEach((button) => {
    button.addEventListener('click', () => button.closest('dialog').close());
  });

  // Income changes alter the paycheck count the settings page confirms with,
  // and the dashboard figures.
  initIncomeOverview({
    onChanged: async () => {
      await refreshProjectStatus();
      await reloadSettings();
      await reloadDashboard();
    },
  });
  initIncomeInsights();
  initInvestmentsInsights();
  // Investment statements count for the currency confirmation of the settings page.
  initInvestmentsOverview({
    onChanged: refreshStatusAndSettings,
  });
  initBankInsights();
  // Bank entries count for the currency confirmation of the settings page (CSD-009 REQ-24).
  initBankOverview({
    onChanged: refreshStatusAndSettings,
  });
  initDebtsInsights();
  // Debt statements count for the currency confirmation of the settings page (CSD-011 REQ-24).
  // A debt's category and house show in the Houses overview and its Edit form (CSD-026 REQ-12).
  initDebtsOverview({
    onChanged: async () => {
      await refreshStatusAndSettings();
      await reloadHousesOverview();
    },
  });
  initHousesInsights();
  // House valuations count for the currency confirmation of the settings page (CSD-015 REQ-25).
  // A sale or its undo settles or unsettles the linked debts, so the Debts overview follows (CSD-026 REQ-3, REQ-4).
  initHousesOverview({
    onChanged: async () => {
      await refreshStatusAndSettings();
      await reloadDebtsOverview();
    },
  });
  initExpensesInsights();
  // Expenses count for the currency confirmation of the settings page (CSD-013 REQ-17).
  initExpensesOverview({
    onChanged: refreshStatusAndSettings,
  });
  // Transactions count for the currency confirmation of the settings page (CSD-032 REQ-18).
  initTransactionsOverview({
    onChanged: refreshStatusAndSettings,
  });
  initTransactionsInsights();
  // Budgets count for the currency confirmation and change the unsaved state (CSD-037 REQ-11, REQ-13).
  initTransactionsBudgets({
    onChanged: refreshStatusAndSettings,
  });
  initNetWorth();
  // The box 3 field of the forms follows the setting and the currency (CSD-044 REQ-1).
  const reloadBox3Forms = () => reloadAll([reloadInvestmentsOverview, reloadBankOverview, reloadDebtsOverview, reloadHousesOverview]);
  initBox3({
    onChanged: async () => {
      await refreshProjectStatus();
      await reloadBox3Forms();
    },
  });
  initRatios();
  // Saved figures count like the ones saved on their own page.
  initUpdate({
    onChanged: async () => {
      await refreshStatusAndSettings();
      await reloadAll([
        reloadIncomeOverview,
        reloadInvestmentsOverview,
        reloadBankOverview,
        reloadDebtsOverview,
        reloadHousesOverview,
        reloadDashboard,
      ]);
    },
  });
  initSetup();
  initCharts();
  // Opening Insights recomputes every chart, so it never shows stale figures.
  const insightReloads = [
    openIncomeInsights,
    reloadExpensesInsightsIfOpen,
    reloadTransactionsInsightsIfOpen,
    reloadBankInsightsIfOpen,
    reloadInvestmentsInsightsIfOpen,
    reloadHousesInsightsIfOpen,
    reloadDebtsInsightsIfOpen,
  ];
  document.querySelector('[data-section="insights"]').addEventListener('click', () => reportFailures(reloadAll(insightReloads)));
  // A change of the people alters every form and every filtered figure, so every page follows (CSD-041).
  initHousehold({
    onChanged: async () => {
      await refreshProjectStatus();
      await reloadEverything();
    },
  });
  // Choosing another person draws every page again with that person's shares (CSD-041 REQ-10).
  initPersonFilter({ onChange: () => reloadEverything() });
  initSettings({
    onChanged: async () => {
      await refreshProjectStatus();
      await reportFailures(reloadAll([reloadBox3]).then(async (failures) => [...failures, ...(await reloadBox3Forms())]));
    },
    onWritten: refreshProjectStatus,
  });
  // A failed autosave keeps the change; the message is not blocking and carries no path (CSD-002 REQ-26).
  await listen('autosave-failed', (event) => showToast(errorText(event.payload)));
  await initUpdates();
  // Everything is drawn again after a project replaced the data, and after a language change (CSD-022 REQ-3).
  // The people come first: the person filter and the Owners blocks need them, and a person who is gone leaves the filter.
  const reloadEverything = async () => {
    const people = await reloadAll([reloadHousehold]);
    return reportFailures([...people, ...(await reloadEverythingElse())]);
  };
  const reloadEverythingElse = () =>
    reloadAll([
      reloadSettings,
      reloadIncomeOverview,
      reloadIncomeInsightsIfOpen,
      reloadInvestmentsOverview,
      reloadInvestmentsInsightsIfOpen,
      reloadBankOverview,
      reloadBankInsightsIfOpen,
      reloadDebtsOverview,
      reloadDebtsInsightsIfOpen,
      reloadHousesOverview,
      reloadHousesInsightsIfOpen,
      reloadExpensesOverview,
      reloadExpensesInsightsIfOpen,
      reloadTransactionsOverview,
      reloadTransactionsInsightsIfOpen,
      reloadBudgetsIfOpen,
      reloadNetWorthIfOpen,
      reloadBox3,
      reloadRatiosIfOpen,
      reloadUpdateIfOpen,
      reloadSetupIfOpen,
      reloadDashboard,
    ]);
  initQuickSearch();
  // A project that was just started or opened shows the setup steps while it is empty (CSD-042).
  let switched = false;
  await initProject({ onReplaced: async () => {
      // A project that replaces the data closes the palette and keeps no results (CSD-039 REQ-15).
      closeQuickSearch({ restoreFocus: false });
      await reloadEverything();
      if (switched) {
        switched = false;
        await reportFailures(reloadAll([startSetup]));
      }
    }, onSwitched: () => {
      switched = true;
      resetUpdate();
      resetCharts();
      // A project that is opened starts on the whole household (CSD-041 REQ-10).
      resetPersonFilter();
      resetAllFilters();
      resetTransactionsManualFilter();
      resetActiveOnly();
      resetBudgets();
      resetViews();
    },
  });
  const redraw = async () => {
    await refreshProjectStatus();
    await reloadEverything();
  };
  onLanguageChange(redraw);
  // A new number format redraws every figure (CSD-029 REQ-3).
  onNumberFormatChange(redraw);
  // Discrete mode redraws every figure as shown or hidden (CSD-030 REQ-3).
  onDiscreteModeChange(redraw);

  // Settings… in the app menu, and ⌘, (CSD-003 REQ-2).
  await listen('menu-action', (event) => {
    if (event.payload === 'open-settings') {
      document.querySelector('[data-section="settings"]').click();
    }
    // Discrete Mode in the View menu, and ⌘⇧D (CSD-030 REQ-11).
    if (event.payload === 'toggle-discrete-mode') toggleDiscreteMode();
    // Quick Search… in the View menu, and ⌘K (CSD-039 REQ-1).
    if (event.payload === 'open-quick-search') toggleQuickSearch();
  });

  // Ctrl shortcuts of the menu on Windows, where the webview keeps the key from the native menu (CSD-038 REQ-8).
  document.addEventListener('keydown', (event) => {
    const id = windowsShortcutId(event);
    if (!id) return;
    event.preventDefault();
    emitLocal('menu-action', id);
  });

  // Opening the dashboard recomputes it, so it never shows stale months.
  document
    .querySelector('[data-section="dashboard"]')
    .addEventListener('click', () => reloadDashboard().catch((e) => showToast(errorText(e))));

  // The people first: the Owners blocks and the person filter need them (CSD-041).
  await reportFailures(reloadAll([reloadHousehold]));
  await reportFailures(
    reloadAll([
      reloadSettings,
      reloadIncomeOverview,
      reloadInvestmentsOverview,
      reloadBankOverview,
      reloadDebtsOverview,
      reloadHousesOverview,
      reloadExpensesOverview,
      reloadTransactionsOverview,
      reloadDashboard,
    ]),
  );
  await reportFailures(reloadAll([startSetup]));
}

start().catch((error) => showToast(errorText(error)));
