use crate::helpers::*;
use crate::ids::CIRCLE_OF_THE_MOON_DRUID;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::target::ObjectFilter;

// Circle of the Moon Druid: Bear Form — During your turn, this creature is a Bear with base power and toughness 4/2. (It loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CIRCLE_OF_THE_MOON_DRUID,
        "Circle of the Moon Druid",
        "{2}{G}",
        &["Human", "Elf", "Druid"],
        2,
        4,
    )
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_subtypes: Some(strings(&["Bear"])),
                set_base_power: Some(4),
                set_base_toughness: Some(2),
                ..Default::default()
            },
        },
    ))
}
