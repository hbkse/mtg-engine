use crate::helpers::*;
use crate::ids::MEDITATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Meditate: Draw four cards. You skip your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MEDITATE, "Meditate", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            Effect::SkipTurns {
                player: PlayerRef::Controller,
                count: Amount::Fixed(1),
            },
        ]),
    )
}
