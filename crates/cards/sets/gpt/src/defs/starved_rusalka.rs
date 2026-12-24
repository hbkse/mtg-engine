use crate::helpers::*;
use crate::ids::STARVED_RUSALKA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Starved Rusalka: {G}, Sacrifice a creature: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STARVED_RUSALKA, "Starved Rusalka", "{G}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{G}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::gain_life(1),
            )
            .with_text("{G}, Sacrifice a creature: You gain 1 life."),
        )
}
