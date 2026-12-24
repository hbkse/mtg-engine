use crate::ids::GYRE_ENGINEER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Gyre Engineer: {T}: Add {G}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GYRE_ENGINEER,
        "Gyre Engineer",
        "{1}{G}{U}",
        &["Vedalken", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Blue])),
    ))
}
