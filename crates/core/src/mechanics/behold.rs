//! Behold (keyword action 701.4): "behold a [quality]" means reveal a
//! [quality] card from your hand or choose a [quality] permanent you
//! control. It appears as a cost ("behold a [quality] or pay [mana]",
//! `Cost::BeholdOrPay`; "behold N [quality] [and exile it]",
//! `Cost::Behold`, also as part of a flashback cost; each paid with
//! `AdditionalCost::Behold`), as an instruction ("you may behold a
//! [quality]. If you do, ...", `ResolutionCost::Behold` in a
//! `PayOrElse`) and as an "as this enters" choice ("you may behold a
//! [quality]; if you don't, it enters tapped",
//! `StaticAbility::BeholdOrEntersTapped`, rule 614.12). A beheld card
//! exiled "with" the spell is its linked "exiled card" (607.2a), which the
//! permanent it becomes keeps (607.2q).
//! The engine checks and pays those where it handles costs and entering;
//! what may be beheld is decided here. A quality whose filter names the
//! hand (`FilterZone::Hand`) is "reveal a [quality] card from your hand"
//! (701.20a) instead: "as this enters, you may reveal a [quality] card
//! from your hand. If you don't, it enters tapped"
//! (`StaticAbility::reveal_from_hand_or_enters_tapped`, 614.12), answered
//! the same way.

use crate::ability::{Ability, StaticAbility};
use crate::action::{AdditionalCost, Payment};
use crate::engine::asker::Asker;
use crate::engine::targets;
use crate::ids::{ObjectId, PlayerId};
use crate::state::GameState;
use crate::target::{FilterZone, ObjectFilter};

impl StaticAbility {
    /// "As this enters, you may reveal a [filter] card from your hand. If
    /// you don't, it enters tapped" (rules 614.12, 701.20a): only a card in
    /// the hand will do, never a permanent.
    pub fn reveal_from_hand_or_enters_tapped(filter: ObjectFilter) -> StaticAbility {
        StaticAbility::BeholdOrEntersTapped {
            filter: ObjectFilter {
                zone: FilterZone::Hand,
                ..filter
            },
        }
    }
}

/// Whether `filter` asks for a card revealed from the hand only (701.20a),
/// not a quality to behold (701.4a).
pub(crate) fn from_hand_only(filter: &ObjectFilter) -> bool {
    filter.zone == FilterZone::Hand
}

/// The object named by `AdditionalCost::Behold`, if any.
pub(crate) fn beheld(payment: &Payment) -> Option<ObjectId> {
    payment.additional.iter().find_map(|c| match c {
        AdditionalCost::Behold(id) => Some(*id),
        _ => None,
    })
}

/// Rules 701.4 / 701.4a: what `player` could behold for `filter`: a matching card in
/// their hand (to reveal) or a matching permanent they control (to choose),
/// other than `source` itself; for a filter naming the hand, only such a
/// card (701.20a).
pub(crate) fn beholdable(
    s: &GameState,
    player: PlayerId,
    filter: &ObjectFilter,
    source: ObjectId,
) -> Vec<ObjectId> {
    s.player(player)
        .hand
        .iter()
        .copied()
        .chain(
            s.permanents_controlled_by(player)
                .into_iter()
                .filter(|_| !from_hand_only(filter)),
        )
        .filter(|id| *id != source)
        .filter(|id| {
            targets::matches_ignoring_zone(s, filter, *id, Asker::new(player, Some(source)))
        })
        .collect()
}

/// Rule 701.4a: what the controller of `object` (entering with "you may
/// behold a [quality]") could behold.
pub(crate) fn candidates_as_enters(s: &GameState, object: ObjectId) -> Vec<ObjectId> {
    let Some(obj) = s.object(object) else {
        return vec![];
    };
    as_enters_filter(s, object).map_or(vec![], |f| beholdable(s, obj.controller, &f, object))
}

/// The quality `object`'s "as this enters, you may behold / reveal"
/// ability asks for, if it has one.
fn as_enters_filter(s: &GameState, object: ObjectId) -> Option<ObjectFilter> {
    s.object(object)?
        .card
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::Static(StaticAbility::BeholdOrEntersTapped { filter }) => Some(filter.clone()),
            _ => None,
        })
}

/// Rule 701.20a: whether `object` entering reveals a card from the hand
/// rather than beholding.
pub(crate) fn reveals_as_enters(s: &GameState, object: ObjectId) -> bool {
    as_enters_filter(s, object).is_some_and(|f| from_hand_only(&f))
}
