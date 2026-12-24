use crate::helpers::*;
use crate::ids::VIRIDIAN_JOINER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ManaProduce;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::mana::ManaType::Green;

// Viridian Joiner: {T}: Add an amount of {G} equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIRIDIAN_JOINER,
        "Viridian Joiner",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        2,
    )
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: vec![Green],
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )))
}
