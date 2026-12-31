use crate::helpers::*;
use crate::ids::CANOPY_TACTICIAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Canopy Tactician: Other Elves you control get +1/+1.
// {T}: Add {G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CANOPY_TACTICIAN,
        "Canopy Tactician",
        "{3}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .you_control()
            .subtype("Elf")
            .other(),
        1,
        1,
    ))
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Green,
            ManaType::Green,
            ManaType::Green,
        ])),
    ))
}
