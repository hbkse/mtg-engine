use crate::ids::SILENT_ATTENDANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Silent Attendant: {T}: You gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILENT_ATTENDANT,
        "Silent Attendant",
        "{2}{W}",
        &["Human", "Cleric"],
        0,
        2,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::gain_life(1))
            .with_text("{T}: You gain 1 life."),
    )
}
