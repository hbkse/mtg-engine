use crate::ids::CONTROL_OF_THE_COURT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Control of the Court: Draw four cards, then discard three cards at random.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONTROL_OF_THE_COURT, "Control of the Court", "{1}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::draw(4),
            Effect::DiscardAtRandom {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        ]),
    )
}
