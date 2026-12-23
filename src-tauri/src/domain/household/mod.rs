//! The household: the people of a project and who owns what (CSD-041).
//!
//! The owner shares are kept here, next to the areas and not inside their
//! records, and are written into the records of the project file (CSD-041
//! REQ-13). An item without a share list belongs 100.00% to the first adult.

mod view;

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::common::{Id, IdKind, MAX_NAME_CHARS};
use super::error::DomainError;

pub use view::{person_view, ItemIndex, OwnedItem};

/// The most people one project can hold (CSD-041 REQ-1).
pub const MAX_PEOPLE: usize = 10;

/// The longest person name, in characters (CSD-041 REQ-2).
const MAX_PERSON_NAME_CHARS: usize = 60;

const _: () = assert!(MAX_PERSON_NAME_CHARS <= MAX_NAME_CHARS);

/// Identifies a [`Person`].
pub type PersonId = Id<Person>;

impl IdKind for Person {
    fn not_found() -> DomainError {
        DomainError::PersonNotFound
    }
}

/// What a person is in the household. Only an adult can earn (CSD-041 REQ-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// A grown-up, who can own a job.
    Adult,
    /// A child, who can own accounts and investments.
    Child,
}

impl Role {
    /// Reads the role the user chose: `adult` or `child`.
    ///
    /// # Errors
    /// Returns `PersonRoleUnsupported` for any other text.
    pub fn parse(text: &str) -> Result<Self, DomainError> {
        match text.trim() {
            "adult" => Ok(Self::Adult),
            "child" => Ok(Self::Child),
            _ => Err(DomainError::PersonRoleUnsupported),
        }
    }
}

/// One member of the household.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// Identifier of the person.
    pub id: PersonId,
    /// The name, unique ignoring case.
    pub name: String,
    /// Adult or child.
    pub role: Role,
}

/// A person's share of an item: a percentage with two decimals.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Owner {
    /// The owner.
    pub person: PersonId,
    /// The share in percent, 0.00 to 100.00.
    pub share: Decimal,
}

/// What kind of thing an owner list belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ItemKind {
    /// A bank account (CSD-009).
    BankAccount,
    /// An investment account (CSD-005).
    Investment,
    /// A house (CSD-015).
    House,
    /// A debt (CSD-011).
    Debt,
    /// A job (CSD-001).
    Job,
}

/// An item that has owners: its kind and its id as text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ItemKey {
    /// The kind.
    pub kind: ItemKind,
    /// The id of the item as text.
    pub id: String,
}

impl ItemKey {
    /// The key of an item.
    #[must_use]
    pub fn new(kind: ItemKind, id: impl std::fmt::Display) -> Self {
        Self {
            kind,
            id: id.to_string(),
        }
    }
}

/// The people and the owner lists of a project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    people: Vec<Person>,
    owners: BTreeMap<ItemKey, Vec<Owner>>,
}

impl Default for Household {
    /// One adult named "Me", with a fixed id so two new projects are equal.
    fn default() -> Self {
        Self {
            people: vec![Person {
                id: PersonId::from_number(1),
                name: "Me".to_owned(),
                role: Role::Adult,
            }],
            owners: BTreeMap::new(),
        }
    }
}

fn hundred() -> Decimal {
    Decimal::ONE_HUNDRED
}

/// Rounds a share to two decimals, half-up (CSD-000 CON-8).
fn round_share(value: Decimal) -> Decimal {
    let mut rounded =
        value.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero);
    rounded.rescale(2);
    rounded
}

impl Household {
    /// The people, in the order they were added.
    #[must_use]
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// One person.
    ///
    /// # Errors
    /// Returns `PersonNotFound` for an unknown id.
    pub fn person(&self, id: PersonId) -> Result<&Person, DomainError> {
        self.people
            .iter()
            .find(|person| person.id == id)
            .ok_or(DomainError::PersonNotFound)
    }

    /// The first adult: the owner of every item that has no owner list yet.
    #[must_use]
    pub fn first_adult(&self) -> Option<&Person> {
        self.people.iter().find(|person| person.role == Role::Adult)
    }

    fn checked_name(&self, text: &str, except: Option<PersonId>) -> Result<String, DomainError> {
        let name = text.trim();
        if name.is_empty() {
            return Err(DomainError::PersonNameRequired);
        }
        if name.chars().count() > MAX_PERSON_NAME_CHARS {
            return Err(DomainError::PersonNameTooLong);
        }
        let lower = name.to_lowercase();
        if self
            .people
            .iter()
            .any(|person| Some(person.id) != except && person.name.to_lowercase() == lower)
        {
            return Err(DomainError::PersonNameDuplicate);
        }
        Ok(name.to_owned())
    }

    /// Adds a person (CSD-041 REQ-1, REQ-2).
    ///
    /// # Errors
    /// Returns a name error, `PersonLimit` or `PersonRoleUnsupported`.
    pub fn add_person(&mut self, name: &str, role: &str) -> Result<Person, DomainError> {
        let role = Role::parse(role)?;
        let name = self.checked_name(name, None)?;
        if self.people.len() >= MAX_PEOPLE {
            return Err(DomainError::PersonLimit);
        }
        let person = Person {
            id: PersonId::new(),
            name,
            role,
        };
        self.people.push(person.clone());
        Ok(person)
    }

    /// Changes the name and role of a person. A person who owns a job stays an
    /// adult, and the last adult stays one.
    ///
    /// # Errors
    /// Returns a name error, `PersonNotFound`, `LastAdult` or `JobOwnerNotAdult`.
    pub fn update_person(
        &mut self,
        id: PersonId,
        name: &str,
        role: &str,
        index: &ItemIndex,
    ) -> Result<Person, DomainError> {
        let role = Role::parse(role)?;
        self.person(id)?;
        let name = self.checked_name(name, Some(id))?;
        if role == Role::Child {
            let adults_left = self
                .people
                .iter()
                .filter(|person| person.id != id && person.role == Role::Adult)
                .count();
            if adults_left == 0 {
                return Err(DomainError::LastAdult);
            }
            if self
                .items_of(id, index)
                .iter()
                .any(|item| item.kind == ItemKind::Job)
            {
                return Err(DomainError::JobOwnerNotAdult);
            }
            if index.has_savings(id) {
                return Err(DomainError::PensionSavingOwnerNotAdult);
            }
        }
        let person = self
            .people
            .iter_mut()
            .find(|person| person.id == id)
            .ok_or(DomainError::PersonNotFound)?;
        person.name = name;
        person.role = role;
        Ok(person.clone())
    }

    /// The person, if they can have a pension saving (CSD-040 REQ-2).
    ///
    /// # Errors
    /// Returns `PensionSavingOwnerNotAdult` for a child or an unknown id.
    pub fn saver(&self, id: PersonId) -> Result<&Person, DomainError> {
        self.people
            .iter()
            .find(|person| person.id == id && person.role == Role::Adult)
            .ok_or(DomainError::PensionSavingOwnerNotAdult)
    }

    /// Removes a person who owns nothing, and who is not the last adult
    /// (CSD-041 REQ-5).
    ///
    /// # Errors
    /// Returns `PersonNotFound`, `PersonHasItems` or `LastAdult`.
    pub fn delete_person(&mut self, id: PersonId, index: &ItemIndex) -> Result<(), DomainError> {
        let person = self.person(id)?;
        if person.role == Role::Adult
            && !self
                .people
                .iter()
                .any(|other| other.id != id && other.role == Role::Adult)
        {
            return Err(DomainError::LastAdult);
        }
        if !self.items_of(id, index).is_empty() || index.has_savings(id) {
            return Err(DomainError::PersonHasItems);
        }
        self.people.retain(|person| person.id != id);
        Ok(())
    }

    /// The owner list of an item: the saved one, or 100.00% for the first adult.
    #[must_use]
    pub fn owners_of(&self, key: &ItemKey) -> Vec<Owner> {
        if let Some(owners) = self.owners.get(key) {
            return owners.clone();
        }
        self.first_adult().map_or_else(Vec::new, |person| {
            let mut share = hundred();
            share.rescale(2);
            vec![Owner {
                person: person.id,
                share,
            }]
        })
    }

    /// The share of one person in an item, 0.00 when there is none.
    #[must_use]
    pub fn share_of(&self, key: &ItemKey, person: PersonId) -> Decimal {
        let mut zero = Decimal::ZERO;
        zero.rescale(2);
        self.owners_of(key)
            .iter()
            .find(|owner| owner.person == person)
            .map_or(zero, |owner| owner.share)
    }

    /// Checks and rounds typed shares: known people once each, 0.00 to 100.00,
    /// adding up to 100.00 (CSD-041 REQ-6, REQ-7). People with 0.00 are left out.
    ///
    /// # Errors
    /// Returns `PersonNotFound` or `SharesInvalid`.
    pub fn checked_owners(
        &self,
        kind: ItemKind,
        owners: &[Owner],
    ) -> Result<Vec<Owner>, DomainError> {
        let mut checked: Vec<Owner> = Vec::new();
        for owner in owners {
            let person = self.person(owner.person)?;
            let share = round_share(owner.share);
            if share.is_sign_negative() || share > hundred() {
                return Err(DomainError::SharesInvalid);
            }
            if checked.iter().any(|seen| seen.person == owner.person) {
                return Err(DomainError::SharesInvalid);
            }
            if kind == ItemKind::Job && person.role != Role::Adult {
                return Err(DomainError::JobOwnerNotAdult);
            }
            if !share.is_zero() {
                checked.push(Owner {
                    person: owner.person,
                    share,
                });
            }
        }
        let total: Decimal = checked.iter().map(|owner| owner.share).sum();
        if total != hundred() || (kind == ItemKind::Job && checked.len() != 1) {
            return Err(DomainError::SharesInvalid);
        }
        Ok(checked)
    }

    /// Saves the owner list of an item after checking it.
    ///
    /// # Errors
    /// As [`Household::checked_owners`].
    pub fn set_owners(&mut self, key: ItemKey, owners: &[Owner]) -> Result<(), DomainError> {
        let checked = self.checked_owners(key.kind, owners)?;
        self.owners.insert(key, checked);
        Ok(())
    }

    /// Gives an item the owner list of another item (a debt linked to a house).
    pub fn copy_owners(&mut self, from: &ItemKey, to: ItemKey) {
        let owners = self.owners_of(from);
        self.owners.insert(to, owners);
    }

    /// The items a person has a share of, with their names.
    #[must_use]
    pub fn items_of(&self, person: PersonId, index: &ItemIndex) -> Vec<view::OwnedItem> {
        index
            .items()
            .iter()
            .filter(|(key, _)| !self.share_of(key, person).is_zero())
            .map(|(key, name)| view::OwnedItem {
                kind: key.kind,
                id: key.id.clone(),
                name: name.clone(),
            })
            .collect()
    }

    /// The people with their owner lists, for the project file.
    pub(crate) fn from_parts(people: Vec<Person>, owners: BTreeMap<ItemKey, Vec<Owner>>) -> Self {
        Self { people, owners }
    }

    /// Checks a household read from a file: the people, and the owner list of
    /// every item (CSD-041 REQ-15).
    ///
    /// # Errors
    /// Returns a domain error for the first problem found.
    pub fn validate(&self, index: &ItemIndex) -> Result<(), DomainError> {
        if self.people.is_empty() || self.people.len() > MAX_PEOPLE {
            return Err(DomainError::PersonLimit);
        }
        let mut seen: Vec<String> = Vec::new();
        for person in &self.people {
            let name = person.name.trim();
            let lower = name.to_lowercase();
            if name != person.name
                || name.is_empty()
                || name.chars().count() > MAX_PERSON_NAME_CHARS
                || seen.contains(&lower)
            {
                return Err(DomainError::PersonNameDuplicate);
            }
            seen.push(lower);
        }
        if self.first_adult().is_none() {
            return Err(DomainError::LastAdult);
        }
        for (key, _) in index.items() {
            let owners = self.owners.get(key).ok_or(DomainError::SharesInvalid)?;
            let mut copy = owners.clone();
            for owner in &mut copy {
                if owner.share.scale() > 2 {
                    return Err(DomainError::SharesInvalid);
                }
            }
            self.checked_owners(key.kind, &copy)?;
        }
        Ok(())
    }
}
