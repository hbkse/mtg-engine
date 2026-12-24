//! Landwalk (rule 702.14), an evasion ability (702.14b) checked as blockers
//! are declared (509.1b, `engine::combat::check_block` through
//! `landwalk_forbids_block`).
//!
//! - 702.14a: "[type]walk", where [type] is a basic land type (the five
//!   `Keyword`s, `Keyword::landwalk_type`) or the card type land with
//!   supertypes or types ("nonbasic landwalk", "snow landwalk"):
//!   `Ability::Landwalk(filter)`, built with `Ability::landwalk(filter)`.
//! - 702.14c: the creature can't be blocked as long as the defending player
//!   (the blocker's controller) controls at least one land of that kind;
//!   "nonbasic" is a land without the basic supertype, so a nonbasic Island
//!   counts.
//! - 702.14d: landwalk abilities don't cancel one another (the blocker's own
//!   landwalk is never read).
//! - 702.14e: several instances of the same kind are redundant (any one
//!   forbids the block).
//! - "Can block creatures with landwalk abilities as though they didn't
//!   have those abilities"
//!   (`Restriction::BlockAsThoughAttackersLacked(Evasion::Landwalk)`):
//!   every kind of landwalk is ignored for that blocker; "creatures with
//!   plainswalk can be blocked as though they didn't have plainswalk"
//!   (`Evasion::LandwalkOf`): that kind only.

use crate::ability::{Ability, Evasion, Keyword, Restriction};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::ObjectFilter;

impl Ability {
    /// "[Quality] landwalk" (rule 702.14a): the land filter, e.g.
    /// `ObjectFilter::permanent().with_type(CardType::Land).not_supertype(Supertype::Basic)` for nonbasic landwalk or
    /// `ObjectFilter::permanent().with_type(CardType::Land).supertype(Supertype::Snow)` for snow
    /// landwalk. The filter is judged with the defending player as "you".
    pub fn landwalk(lands: ObjectFilter) -> Ability {
        Ability::Landwalk(lands)
    }

    /// "[Land type]walk" (rule 702.14a): the basic land types' are flags
    /// (`Keyword::Islandwalk`).
    pub fn landwalk_of_type(land_type: &str) -> Ability {
        Keyword::landwalk(land_type).map_or_else(
            || {
                Ability::landwalk(
                    ObjectFilter::permanent()
                        .with_type(crate::card::CardType::Land)
                        .subtype(land_type),
                )
            },
            Ability::Keyword,
        )
    }
}

impl Keyword {
    /// The landwalk of a basic land type (rule 702.14a).
    pub(crate) fn landwalk(land_type: &str) -> Option<Keyword> {
        [
            Keyword::Plainswalk,
            Keyword::Islandwalk,
            Keyword::Swampwalk,
            Keyword::Mountainwalk,
            Keyword::Forestwalk,
        ]
        .into_iter()
        .find(|k| k.landwalk_type() == Some(land_type))
    }
}

/// `KeywordAbility::Landwalk`: whether the ability is a landwalk of any
/// kind (rule 702.14a).
pub(crate) fn is_landwalk(ability: &Ability) -> bool {
    match ability {
        Ability::Landwalk(_) => true,
        Ability::Keyword(k) => k.landwalk_type().is_some(),
        _ => false,
    }
}

/// Rule 702.14c: the land a landwalk of `attacker` names that `defender`
/// controls, if any — that landwalk forbids any of `defender`'s creatures
/// to block it — unless `blocker` may block as though it had none.
pub(crate) fn landwalk_forbids_block(
    s: &GameState,
    defender: PlayerId,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Option<ObjectId> {
    let _layers = s.layer_session();
    let abilities = s.ability_list(attacker);
    if !abilities.iter().any(is_landwalk) {
        return None;
    }
    if s.restricted(blocker, |r| {
        matches!(
            r,
            Restriction::BlockAsThoughAttackersLacked(Evasion::Landwalk)
        )
    }) {
        return None;
    }
    let ignored: Vec<Keyword> = s
        .restrictions_of(blocker)
        .into_iter()
        .filter_map(|(r, _, _)| match r {
            Restriction::BlockAsThoughAttackersLacked(Evasion::LandwalkOf(k)) => Some(k),
            _ => None,
        })
        .collect();
    for a in abilities.iter() {
        if matches!(a, Ability::Keyword(k) if ignored.contains(k)) {
            continue;
        }
        let walked = s.permanents().find(|o| {
            o.controller == defender
                && match a {
                    Ability::Keyword(k) => k.landwalk_type().is_some_and(|land_type| {
                        s.characteristics_arc(o.id).is_some_and(|c| {
                            c.is_land() && c.subtypes.iter().any(|t| t == land_type)
                        })
                    }),
                    Ability::Landwalk(lands) => {
                        s.characteristics_arc(o.id).is_some_and(|c| c.is_land())
                            && targets::object_matches(
                                s,
                                lands,
                                o.id,
                                Asker::new(defender, Some(attacker)),
                            )
                    }
                    _ => false,
                }
        });
        if let Some(land) = walked {
            return Some(land.id);
        }
    }
    None
}
