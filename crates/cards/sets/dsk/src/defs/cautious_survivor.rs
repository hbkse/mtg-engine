use crate::helpers::*;
use crate::ids::CAUTIOUS_SURVIVOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cautious Survivor: Survival — At the beginning of your second main phase, if this creature is tapped, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAUTIOUS_SURVIVOR,
        "Cautious Survivor",
        "{3}{G}",
        &["Elf", "Survivor"],
        4,
        4,
    )
    .with_ability(survival(
        vec![],
        Effect::gain_life(2),
        "Survival — At the beginning of your second main phase, if this creature is tapped, you gain 2 life.",
    ))
}
