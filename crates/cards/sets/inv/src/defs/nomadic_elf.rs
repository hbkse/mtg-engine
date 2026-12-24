use crate::helpers::*;
use crate::ids::NOMADIC_ELF;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Nomadic Elf: {1}{G}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NOMADIC_ELF,
        "Nomadic Elf",
        "{1}{G}",
        &["Elf", "Nomad"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![mana("{1}{G}")],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
