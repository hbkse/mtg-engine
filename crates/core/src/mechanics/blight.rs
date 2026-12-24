//! Blight (keyword action 701.68): "blight N" means to put N -1/-1
//! counters on a creature you control (701.68a).
//!
//! - As an instruction: `Effect::Blight` ("[player] blights N", "you may
//!   blight N. If you do / If you don't, ..."): the player chooses the
//!   creature as it resolves (`EffectChoice::Blight`, answered with
//!   `ChooseObjects`), which is then "the blighted creature"
//!   (`Name::BLIGHTED`, 701.68c); a player with no creature that can
//!   have the counters can't choose to blight (701.68b), so the "if you
//!   don't" branch follows.
//! - As a cost: `Cost::Blight(N)` ("{T}, Blight 1: ..."), `Cost::BlightX`
//!   ("As an additional cost to cast this spell, blight X"),
//!   `Cost::BlightOrPay` ("blight 2 or pay {1}"), each paid with the
//!   creature named in the payment (`AdditionalCost::Blight`); "As an
//!   additional cost to cast this spell, you may blight N" is
//!   `Ability::OptionalAdditionalCost(Cost::Blight(N))`, chosen with
//!   `AdditionalCost::OptionalCost` (118.8b), and "if this spell's
//!   additional cost was paid" is `Condition::AdditionalCostPaid`.

use crate::ability::Cost;
use crate::effect::{Amount, Effect, PlayerRef};
use crate::ids::{ObjectId, PlayerId};
use crate::object::CounterKind;
use crate::state::GameState;

/// Rules 701.68a-b / 113.6i: the creatures `player` can blight: those they
/// control that can have -1/-1 counters put on them.
pub(crate) fn blightable(s: &GameState, player: PlayerId) -> Vec<ObjectId> {
    s.creatures_controlled_by(player)
        .into_iter()
        .filter(|id| !s.cant_have_counters(*id, &CounterKind::MinusOneMinusOne))
        .collect()
}

impl Effect {
    /// "Blight N" (rule 701.68a): you put N -1/-1 counters on a creature
    /// you control.
    pub fn blight(n: i32) -> Effect {
        Effect::Blight {
            player: PlayerRef::Controller,
            count: Amount::Fixed(n),
            optional: false,
            then: None,
            otherwise: None,
        }
    }

    /// "You may blight N. If you do, [then]" (rules 701.68a-b).
    pub fn may_blight(n: i32, then: Effect) -> Effect {
        Effect::Blight {
            player: PlayerRef::Controller,
            count: Amount::Fixed(n),
            optional: true,
            then: Some(Box::new(then)),
            otherwise: None,
        }
    }
}

impl Cost {
    /// "Blight N" as a cost (rule 701.68a).
    pub fn blight(n: u32) -> Cost {
        Cost::Blight(n)
    }
}
