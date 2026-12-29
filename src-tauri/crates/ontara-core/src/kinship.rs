//! Who someone's relatives are, and what each one is to them.
//!
//! Derived from family ties and partnerships only: nothing is recorded. It reaches three
//! generations up and down, plus siblings, uncles and aunts, nieces and nephews and cousins.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::being::{FamilyTie, Partnership, PartnershipEndReason};
use crate::identifier::EntityId;

/// What a relative is to the person the tree is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kin {
    Focus,
    Spouse,
    Partner,
    Parent,
    Grandparent,
    GreatGrandparent,
    Child,
    Grandchild,
    GreatGrandchild,
    Sibling,
    HalfSibling,
    UncleAunt,
    NieceNephew,
    Cousin,
    /// Another parent of one of their children, with no partnership recorded.
    CoParent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Relative {
    pub entity: EntityId,
    /// Generations above (positive) or below (negative) the focus.
    pub generation: i8,
    pub kin: Kin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Gender {
    Male,
    Female,
}

impl Gender {
    /// The gender the author's free text says, when it is one the interface has words for.
    #[must_use]
    pub fn from_words(text: &str) -> Option<Self> {
        match text.trim().to_lowercase().as_str() {
            "male" | "man" | "m" | "masculino" | "hombre" | "varón" | "varon" => Some(Self::Male),
            "female" | "woman" | "f" | "femenino" | "mujer" => Some(Self::Female),
            _ => None,
        }
    }
}

type Links = BTreeMap<EntityId, BTreeSet<EntityId>>;

fn of(links: &Links, people: &BTreeSet<EntityId>) -> BTreeSet<EntityId> {
    people
        .iter()
        .filter_map(|person| links.get(person))
        .flatten()
        .copied()
        .collect()
}

struct Found(Vec<Relative>, BTreeSet<EntityId>);

impl Found {
    /// The first thing someone is found to be wins, so the closest tie is added first.
    fn add(&mut self, people: &BTreeSet<EntityId>, generation: i8, kin: Kin) {
        for &entity in people {
            if self.1.insert(entity) {
                self.0.push(Relative {
                    entity,
                    generation,
                    kin,
                });
            }
        }
    }
}

/// The focus and their relatives.
#[must_use]
pub fn relatives(
    focus: EntityId,
    ties: &[FamilyTie],
    partnerships: &[Partnership],
) -> Vec<Relative> {
    let mut parents = Links::new();
    let mut children = Links::new();
    for tie in ties {
        parents.entry(tie.child).or_default().insert(tie.parent);
        children.entry(tie.parent).or_default().insert(tie.child);
    }
    let me = BTreeSet::from([focus]);
    let mut found = Found(Vec::new(), BTreeSet::new());
    found.add(&me, 0, Kin::Focus);

    for partnership in partnerships {
        let other = if partnership.first == focus {
            partnership.second
        } else if partnership.second == focus {
            partnership.first
        } else {
            continue;
        };
        let current = matches!(
            partnership.end_reason,
            None | Some(PartnershipEndReason::Ongoing)
        );
        let kin = if current && partnership.kind.as_str() == "marriage" {
            Kin::Spouse
        } else {
            Kin::Partner
        };
        found.add(&BTreeSet::from([other]), 0, kin);
    }

    let mut level = me.clone();
    for (generation, kin) in [
        (1, Kin::Parent),
        (2, Kin::Grandparent),
        (3, Kin::GreatGrandparent),
    ] {
        level = of(&parents, &level);
        found.add(&level, generation, kin);
    }
    level.clone_from(&me);
    for (generation, kin) in [
        (-1, Kin::Child),
        (-2, Kin::Grandchild),
        (-3, Kin::GreatGrandchild),
    ] {
        level = of(&children, &level);
        found.add(&level, generation, kin);
    }

    let mine = of(&parents, &me);
    let mut siblings = of(&children, &mine);
    siblings.remove(&focus);
    for &sibling in &siblings {
        let theirs = of(&parents, &BTreeSet::from([sibling]));
        // Only say "half" when both have two parents on record and they differ.
        let kin = if mine.len() > 1 && theirs.len() > 1 && mine != theirs {
            Kin::HalfSibling
        } else {
            Kin::Sibling
        };
        found.add(&BTreeSet::from([sibling]), 0, kin);
    }

    let mut uncles = BTreeSet::new();
    for &parent in &mine {
        let their_parents = of(&parents, &BTreeSet::from([parent]));
        uncles.extend(of(&children, &their_parents));
    }
    uncles.retain(|person| !mine.contains(person));
    found.add(&uncles, 1, Kin::UncleAunt);
    found.add(&of(&children, &siblings), -1, Kin::NieceNephew);
    found.add(&of(&children, &uncles), 0, Kin::Cousin);
    found.add(&of(&parents, &of(&children, &me)), 0, Kin::CoParent);
    found.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timestamp::Timestamp;
    use crate::type_key::TypeKey;

    #[test]
    fn each_relative_is_named_by_what_they_are_to_the_focus() {
        let [
            grandma,
            mum,
            dad,
            uncle,
            me,
            brother,
            cousin,
            child,
            grandchild,
            wife,
        ] = std::array::from_fn(|_| EntityId::generate());
        let now = Timestamp::from_unix_millis(0);
        let ties: Vec<_> = [
            (grandma, mum),
            (grandma, uncle),
            (mum, me),
            (dad, me),
            (mum, brother),
            (dad, brother),
            (uncle, cousin),
            (me, child),
            (child, grandchild),
        ]
        .into_iter()
        .map(|(parent, of_child)| {
            FamilyTie::new(parent, of_child, TypeKey::from_static("biological"), now)
        })
        .collect();
        let marriage = Partnership::new(wife, me, TypeKey::from_static("marriage"), now);

        let found = relatives(me, &ties, &[marriage]);
        let kin = |person| {
            found
                .iter()
                .find(|relative| relative.entity == person)
                .map(|relative| (relative.kin, relative.generation))
        };

        assert_eq!(kin(grandma), Some((Kin::Grandparent, 2)));
        assert_eq!(kin(mum), Some((Kin::Parent, 1)));
        assert_eq!(kin(uncle), Some((Kin::UncleAunt, 1)));
        assert_eq!(kin(brother), Some((Kin::Sibling, 0)));
        assert_eq!(kin(cousin), Some((Kin::Cousin, 0)));
        assert_eq!(kin(child), Some((Kin::Child, -1)));
        assert_eq!(kin(grandchild), Some((Kin::Grandchild, -2)));
        assert_eq!(kin(wife), Some((Kin::Spouse, 0)));
    }
}
