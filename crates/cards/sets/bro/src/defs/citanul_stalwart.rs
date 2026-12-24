use crate::helpers::*;
use crate::ids::CITANUL_STALWART;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Citanul Stalwart: {T}, Tap an untapped artifact or creature you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CITANUL_STALWART,
        "Citanul Stalwart",
        "{G}",
        &["Elf", "Druid", "Soldier"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![
            Cost::Tap,
            Cost::tap_matching(artifact_or_creature().you_control(), 1),
        ],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
