use crate::ids::BRAIDWOOD_CUP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Braidwood Cup: {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BRAIDWOOD_CUP, "Braidwood Cup", "{3}").with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{T}: You gain 1 life."),
    )
}
