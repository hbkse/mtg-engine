//! Investigate (keyword action 701.16): "Investigate" means "Create a Clue
//! token" (701.16a). Each investigation is followed by
//! `Effect::Investigated`, which fires `GameEvent::Investigated` for
//! "whenever you investigate" ([`Trigger::investigates`]); "investigate N
//! times" is N investigations in a row (608.2c), each its own event.

use crate::ability::{Trigger, Who};
use crate::card::OracleId;
use crate::effect::{Amount, Effect, PlayerRef};
use crate::event::{EventFilter, EventKind};
use crate::registry;

/// The Clue token's oracle id (`cards::token_ids::CLUE`; the test suite
/// checks they agree). Its definition is with the other tokens, in the
/// cards crate.
pub const CLUE: OracleId = OracleId::from_static("496e1083-c792-40a4-adf4-fec1d559cd5e");

impl Effect {
    /// Investigate (rule 701.16a): "Create a Clue token."
    pub fn investigate() -> Effect {
        Effect::investigate_once(PlayerRef::Controller)
    }

    /// "[Player] investigates [N times]" / "investigate for each ..."
    /// (rule 701.16a): `times` investigations by `player`, the number
    /// determined as it begins (608.2c, 107.3c).
    pub fn investigate_by(player: PlayerRef, times: Amount) -> Effect {
        Effect::Repeat {
            times,
            effect: Box::new(Effect::investigate_once(player)),
        }
    }

    fn investigate_once(player: PlayerRef) -> Effect {
        Effect::seq(vec![
            Effect::create_tokens_for(
                player,
                registry::token(&CLUE).expect("the Clue token (a compiled token)"),
                Amount::Fixed(1),
            ),
            Effect::Investigated { player },
        ])
    }
}

impl Trigger {
    /// "Whenever [who] investigate[s]" (rule 701.16a): once for each
    /// investigation; with `.nth(1)` on the filter, "for the first time each
    /// turn".
    pub fn investigates(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Investigated).by(who))
    }

    /// "Whenever [who] investigate[s] for the first time each turn" (rule
    /// 701.16a).
    pub fn investigates_first_time_each_turn(who: Who) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::Investigated).by(who).nth(1))
    }
}
