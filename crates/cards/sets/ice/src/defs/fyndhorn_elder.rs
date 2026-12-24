use crate::helpers::*;
use crate::ids::FYNDHORN_ELDER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Green;

// Fyndhorn Elder: {T}: Add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FYNDHORN_ELDER,
        "Fyndhorn Elder",
        "{2}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Green, Green])),
    ))
}
