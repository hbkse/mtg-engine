use crate::helpers::*;
use crate::ids::CIRCLE_OF_DREAMS_DRUID;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Circle of Dreams Druid: {T}: Add {G} for each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIRCLE_OF_DREAMS_DRUID,
        "Circle of Dreams Druid",
        "{G}{G}{G}",
        &["Elf", "Druid"],
        2,
        1,
    )
    .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Per {
        mana: ManaType::Green,
        filter: creatures_you_control(),
    })))
}
