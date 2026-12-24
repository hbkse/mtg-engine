use crate::helpers::*;
use crate::ids::FOUNTAIN_OF_YOUTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fountain of Youth: {2}, {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FOUNTAIN_OF_YOUTH, "Fountain of Youth", "{0}").with_ability(
        Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{2}, {T}: You gain 1 life."),
    )
}
