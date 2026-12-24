use crate::ids::SOULMENDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soulmender: {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULMENDER, "Soulmender", "{W}", &["Human", "Cleric"], 1, 1)
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
                .with_text("{T}: You gain 1 life."),
        )
}
