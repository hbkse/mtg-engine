use crate::helpers::*;
use crate::ids::LLANOWAR_TRIBE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;

// Llanowar Tribe: {T}: Add {G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LLANOWAR_TRIBE,
        "Llanowar Tribe",
        "{G}{G}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Green, Green, Green])),
    ))
}
