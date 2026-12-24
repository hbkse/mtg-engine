use crate::helpers::*;
use crate::ids::ANCESTORS_PROPHET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ancestor's Prophet: Tap five untapped Clerics you control: You gain 10 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANCESTORS_PROPHET,
        "Ancestor's Prophet",
        "{4}{W}",
        &["Human", "Cleric"],
        1,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(of_type("Cleric").you_control(), 5)],
            vec![],
            Effect::gain_life(10),
        )
        .with_text("Tap five untapped Clerics you control: You gain 10 life."),
    )
}
