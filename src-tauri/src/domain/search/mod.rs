//! Quick search over the open project (CSD-039): which records match a typed
//! query, in which order, and how many are shown. Pure: no Tauri, no IO.
//!
//! The search never looks at an amount (CSD-039 REQ-13) and never at a note
//! (NG-8). Pages are not project data; the frontend lists them itself.

mod entries;
mod fold;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use super::project_data::ProjectData;

pub use fold::fold;

/// The most results one answer holds, and the most a query is cut to (REQ-19).
pub const MAX_LIMIT: u32 = 50;

/// The most characters of a query that count (REQ-19).
pub const MAX_QUERY_CHARS: usize = 100;

/// How many results a group shows before it is expanded (REQ-7).
pub const GROUP_SIZE: usize = 5;

/// The sort of record a result is. The order is the order of the groups
/// (REQ-4, REQ-7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A person of the household.
    Person,
    /// A job of the income area.
    Job,
    /// A paycheck or an annual statement of a job.
    Paycheck,
    /// An investment account.
    InvestmentAccount,
    /// A statement of an investment account.
    InvestmentStatement,
    /// A bank account.
    BankAccount,
    /// An entry (balance) of a bank account.
    BankEntry,
    /// A house.
    House,
    /// A valuation of a house.
    HouseValuation,
    /// A debt.
    Debt,
    /// A statement of a debt.
    DebtStatement,
    /// An expense.
    Expense,
    /// A transaction account.
    TransactionAccount,
    /// A transaction category.
    Category,
    /// A categorisation rule.
    Rule,
    /// A bank transaction.
    Transaction,
    /// A budget of a category.
    Budget,
}

impl Kind {
    /// Every kind, in the order of the groups.
    pub const ALL: [Self; 17] = [
        Self::Person,
        Self::Job,
        Self::Paycheck,
        Self::InvestmentAccount,
        Self::InvestmentStatement,
        Self::BankAccount,
        Self::BankEntry,
        Self::House,
        Self::HouseValuation,
        Self::Debt,
        Self::DebtStatement,
        Self::Expense,
        Self::TransactionAccount,
        Self::Category,
        Self::Rule,
        Self::Transaction,
        Self::Budget,
    ];
}

/// What a finished record is (REQ-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// A house that was sold.
    Sold,
    /// A debt that was settled.
    Settled,
}

/// One result row. It holds no amount (REQ-9, REQ-13).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SearchResult {
    /// The kind of record.
    pub kind: Kind,
    /// What the page needs to find the record again: the id, or for a record
    /// without an id of its own `<owner id>|<period or date>` (CSD-039 section 5).
    pub id: String,
    /// The name shown.
    pub name: String,
    /// The secondary text shown beside the name, if any.
    pub detail: Option<String>,
    /// Whether `detail` is a label of the app (translated) and not text of the user.
    pub detail_is_label: bool,
    /// The status of a finished record.
    pub status: Option<Status>,
}

/// The results of one kind.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SearchGroup {
    /// The kind of every result of the group.
    pub kind: Kind,
    /// How many records match, whether they are shown or not.
    pub total: usize,
    /// The results shown, best first.
    pub results: Vec<SearchResult>,
}

/// The answer to one query: the groups that have a match, in group order.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SearchAnswer {
    /// The groups with at least one result shown.
    pub groups: Vec<SearchGroup>,
}

/// A record the search can find, with the texts a query is matched against.
pub(crate) struct Entry {
    pub(crate) result: SearchResult,
    /// The texts the query is matched against, already folded.
    pub(crate) texts: Vec<String>,
}

/// Searches `data` for `query` (CSD-039 REQ-6, REQ-7, REQ-19).
///
/// The query is cut to [`MAX_QUERY_CHARS`] characters and `limit` is brought into
/// `1..=`[`MAX_LIMIT`]. Without `kind` every kind is searched and a group shows at
/// most [`GROUP_SIZE`] results; with `kind` only that kind is searched and the
/// group shows up to `limit`. A query without a word has no results.
#[must_use]
pub fn search(data: &ProjectData, query: &str, limit: u32, kind: Option<Kind>) -> SearchAnswer {
    let limit = usize::try_from(limit.clamp(1, MAX_LIMIT)).unwrap_or(1);
    let query: String = query.chars().take(MAX_QUERY_CHARS).collect();
    let words: Vec<String> = fold(&query).split_whitespace().map(str::to_owned).collect();
    if words.is_empty() {
        return SearchAnswer::default();
    }
    let all = entries::all(data);
    let group_cap = if kind.is_some() { limit } else { GROUP_SIZE };
    let mut remaining = limit;
    let mut groups = Vec::new();
    for group_kind in Kind::ALL {
        if remaining == 0 {
            break;
        }
        if kind.is_some_and(|wanted| wanted != group_kind) {
            continue;
        }
        let mut matches: Vec<&Entry> = all
            .iter()
            .filter(|entry| entry.result.kind == group_kind && matches_all(entry, &words))
            .collect();
        if matches.is_empty() {
            continue;
        }
        let total = matches.len();
        matches.sort_by_cached_key(|entry| rank(entry, &words));
        let shown = group_cap.min(remaining);
        let results: Vec<SearchResult> = matches
            .into_iter()
            .take(shown)
            .map(|entry| entry.result.clone())
            .collect();
        remaining -= results.len();
        groups.push(SearchGroup {
            kind: group_kind,
            total,
            results,
        });
    }
    SearchAnswer { groups }
}

/// Whether every word is found in one of the entry's texts (REQ-6).
fn matches_all(entry: &Entry, words: &[String]) -> bool {
    words
        .iter()
        .all(|word| entry.texts.iter().any(|text| text.contains(word.as_str())))
}

/// The sort key of a match: names that start with the first word first, then by
/// folded name. Equal names, such as the statements of one month, are ordered by
/// their detail, because ids are random; the id only settles what is left so the
/// order never depends on the file (REQ-7).
fn rank(entry: &Entry, words: &[String]) -> (u8, String, String, String) {
    let name = fold(&entry.result.name);
    let starts = words
        .first()
        .is_some_and(|word| name.starts_with(word.as_str()));
    let detail = entry
        .result
        .detail
        .as_deref()
        .map_or_else(String::new, fold);
    (u8::from(!starts), name, detail, entry.result.id.clone())
}
