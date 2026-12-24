//! Recruit (keyword action 701.70): draw, discard, and a Human Soldier
//! token if the discarded card was nonland; a sequence of existing effects.

use crate::card::OracleId;
use crate::effect::{Condition, Effect, Objects, PlayerRef};
use crate::registry;
use crate::target::{FilterZone, ObjectFilter};

/// The Human Soldier token's oracle id (`cards::token_ids::HUMAN_SOLDIER_1_1_WHITE`;
/// the test suite checks they agree). Its definition is with the other
/// tokens, in the cards crate.
pub const HUMAN_SOLDIER: OracleId = OracleId::from_static("a4095286-d51b-4527-b6ce-23aa539fc23a");

impl Effect {
    /// Recruit (rule 701.70a): "Draw a card, then discard a card. If you
    /// discarded a nonland card this way, create a 1/1 white Human Soldier
    /// creature token."
    pub fn recruit() -> Effect {
        Effect::seq(vec![
            Effect::draw(1),
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(crate::effect::Amount::Fixed(1)),
            }
            .named("discarded"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("discarded"),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .not_type(crate::card::CardType::Land),
                },
                Effect::create_tokens(
                    registry::token(&HUMAN_SOLDIER)
                        .expect("the Human Soldier token (a compiled token)"),
                    1,
                ),
            ),
        ])
    }
}
