use crate::ids::BRINDLE_BOAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Brindle Boar: Sacrifice this creature: You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRINDLE_BOAR, "Brindle Boar", "{2}{G}", &["Boar"], 2, 2).with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::gain_life(4))
            .with_text("Sacrifice this creature: You gain 4 life."),
    )
}
