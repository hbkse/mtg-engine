use crate::helpers::*;
use crate::ids::MORGUE_THRULL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Morgue Thrull: Sacrifice this creature: Mill three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORGUE_THRULL, "Morgue Thrull", "{2}{B}", &["Thrull"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                },
            )
            .with_text("Sacrifice this creature: Mill three cards."),
        )
}
