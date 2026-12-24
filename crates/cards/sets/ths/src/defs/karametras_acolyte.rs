use crate::helpers::*;
use crate::ids::KARAMETRAS_ACOLYTE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};

// Karametra's Acolyte: {T}: Add an amount of {G} equal to your devotion to green.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARAMETRAS_ACOLYTE,
        "Karametra's Acolyte",
        "{3}{G}",
        &["Human", "Druid"],
        1,
        4,
    )
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: vec![ManaType::Green],
            count: Amount::Devotion(vec![Color::Green]),
        },
    )))
}
