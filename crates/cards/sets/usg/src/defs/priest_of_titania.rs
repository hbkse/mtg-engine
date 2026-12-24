use crate::helpers::*;
use crate::ids::PRIEST_OF_TITANIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Priest of Titania: {T}: Add {G} for each Elf on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIEST_OF_TITANIA,
        "Priest of Titania",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(Ability::mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Per {
            mana: ManaType::Green,
            filter: ObjectFilter::permanent().subtype("Elf"),
        }),
    ))
}
