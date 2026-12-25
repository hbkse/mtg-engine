//! Sneak (rule 702.190): "Sneak [cost]" means "Any time you could cast an
//! instant during your declare blockers step, you may cast this spell by
//! paying [cost] and returning an unblocked creature you control to its
//! owner's hand rather than paying this spell's mana cost."
//!
//! - The alternative cost (118.9, chosen with `AlternativeCost::Sneak`):
//!   extension point `mechanics::alternative_cost` ([`cost`]); its timing,
//!   which lets even a sorcery or creature spell be cast then: extension
//!   point `mechanics::alternative_cost_timing` ([`window_open`]).
//! - The creature returned is named in the payment
//!   (`AdditionalCost::Return`), checked and returned with the other costs
//!   (601.2h) through `mechanics::declared_costs` / `pay_declared_costs`
//!   ([`returnable`]).
//! - Rule 702.190b: a permanent spell whose sneak cost was paid enters
//!   tapped and attacking what the returned creature was attacking: the
//!   spell's `enters_attacking` (rule 506.3a, applied as it enters; shared
//!   with ninjutsu, 702.49c). "If its sneak cost was paid" is
//!   `Condition::AlternativeCostPaid(AlternativeCost::Sneak)`.
//! - Sneak granted to cards in a graveyard ("creature cards in your
//!   graveyard have sneak {3}{B}. You may cast creature spells from your
//!   graveyard using their sneak abilities") is an `Ability::Sneak` and an
//!   `Ability::CastFromGraveyardUsing(AlternativeCost::Sneak)` granted by
//!   `StaticAbility::GrantAbility` (601.3).

use crate::ability::Ability;
use crate::action::{AlternativeCost, Payment};
use crate::error::InvalidAction;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::state::GameState;
use crate::turn::Step;

impl Ability {
    /// Sneak [cost] (rule 702.190a).
    pub fn sneak(cost: &str) -> Ability {
        Ability::Sneak(ManaCost::parse(cost).expect("bad sneak cost"))
    }
}

/// Rule 702.190a: "any time you could cast an instant during your declare
/// blockers step" (priority itself is checked by `apply`).
pub(crate) fn window_open(s: &GameState, player: PlayerId, payment: &Payment) -> bool {
    payment.alternative == Some(AlternativeCost::Sneak) && in_window(s, player)
}

/// Rule 702.190a: it's `player`'s declare blockers step.
fn in_window(s: &GameState, player: PlayerId) -> bool {
    s.turn.active_player == player
        && crate::lookups::step_now(s, |step| step == Step::DeclareBlockers)
}

/// Rule 702.190a: the sneak cost replaces the mana cost (118.9a), only
/// during its caster's declare blockers step; `abilities` are the card's
/// as it's cast (a granted sneak counts, 613.1f). With several sneak
/// abilities, each is a different alternative cost; `instance` is the one
/// announced (601.2b), the first if `None`.
pub(crate) fn cost(
    s: &GameState,
    player: PlayerId,
    abilities: &[Ability],
    instance: Option<usize>,
) -> Result<ManaCost, InvalidAction> {
    if !in_window(s, player) {
        return Err(InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-sneak-timing"),
        });
    }
    abilities
        .iter()
        .filter_map(|a| match a {
            Ability::Sneak(cost) => Some(cost.clone()),
            _ => None,
        })
        .nth(instance.unwrap_or(0))
        .ok_or_else(|| InvalidAction::InvalidChoice {
            reason: crate::i18n::msg!("errors-no-such-sneak"),
        })
}

/// Rules 702.190a / 509.1h: an unblocked creature `player` controls: an
/// attacking creature no creature blocked, once blockers are declared.
pub(crate) fn returnable(s: &GameState, player: PlayerId, id: ObjectId) -> bool {
    s.turn.blockers_declared
        && s.object(id).is_some_and(|o| {
            o.is_on_battlefield() && o.controller == player && o.is_attacking() && !o.blocked
        })
        && s.is_creature(id)
}
