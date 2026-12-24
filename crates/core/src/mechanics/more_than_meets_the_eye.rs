//! More Than Meets the Eye (rule 702.162): "More Than Meets the Eye
//! [cost]" means "You may cast this card converted by paying [cost] rather
//! than its mana cost" (702.162a).
//!
//! - The keyword is `Ability::MoreThanMeetsTheEye`, on a double-faced
//!   card's front face (`Ability::more_than_meets_the_eye("{cost}")`).
//! - Cast converted: with `AlternativeCost::MoreThanMeetsTheEye` in the
//!   payment, `casting::cast_spell` turns the card over first
//!   ([`begin_casting`], `double_faced::cast_transformed`, rules 712.8a /
//!   712.8c), judging the ability by the front face (712.8d). The spell has
//!   its back face's characteristics and its front face's mana value
//!   (712.6b), and enters with its back face up (712.10).
//! - It works in any zone the card may be cast from, so it gives no
//!   permission of its own; the cost replaces the mana cost (118.9a,
//!   extension point `mechanics::alternative_cost`, [`cost`]).
//!
//! Converting (701.28) is `Effect::Convert`: transforming, in every way.

use crate::ability::Ability;
use crate::action::{AlternativeCost, Payment};
use crate::card::CardDefinition;
use crate::error::InvalidAction;
use crate::ids::ObjectId;
use crate::mana::ManaCost;
use crate::state::GameState;

impl Ability {
    /// More Than Meets the Eye [cost] (rule 702.162a).
    pub fn more_than_meets_the_eye(cost: &str) -> Ability {
        Ability::MoreThanMeetsTheEye(
            ManaCost::parse(cost).expect("bad More Than Meets the Eye cost"),
        )
    }
}

/// Rules 702.162a / 118.9a: the cost that replaces the mana cost, printed
/// on the card's front face.
pub(crate) fn cost(def: &CardDefinition) -> Result<ManaCost, InvalidAction> {
    def.front_face_definition()
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::MoreThanMeetsTheEye(cost) => Some(cost.clone()),
            _ => None,
        })
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!(
                "errors-no-more-than-meets-the-eye",
                card = crate::i18n::Arg::name(&def.name)
            ),
        })
}

/// Rules 702.162a / 712.8a: casting `card` for its More Than Meets the Eye
/// cost turns it over before anything about the spell is checked.
pub(crate) fn begin_casting(
    s: &mut GameState,
    card: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    if payment.alternative != Some(AlternativeCost::MoreThanMeetsTheEye) {
        return Ok(());
    }
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    cost(&obj.card)?;
    crate::mechanics::double_faced::cast_transformed(s, card)
}
