use crate::ids::MARBLE_CHALICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Marble Chalice: {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MARBLE_CHALICE, "Marble Chalice", "{2}{W}").with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{T}: You gain 1 life."),
    )
}
