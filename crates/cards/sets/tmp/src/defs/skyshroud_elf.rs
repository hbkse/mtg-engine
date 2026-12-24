use crate::helpers::*;
use crate::ids::SKYSHROUD_ELF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Skyshroud Elf: {T}: Add {G}.
// {1}: Add {R} or {W}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_ELF,
        "Skyshroud Elf",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::tap_for_mana(ManaType::Green))
    .with_ability(mana_ability(
        vec![mana("{1}")],
        Effect::produce(ManaProduce::Choice {
            options: vec![ManaType::Red, ManaType::White],
            count: 1,
        }),
    ))
}
