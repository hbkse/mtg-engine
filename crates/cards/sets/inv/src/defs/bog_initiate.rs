use crate::helpers::*;
use crate::ids::BOG_INITIATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Bog Initiate: {1}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOG_INITIATE,
        "Bog Initiate",
        "{1}{B}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{1}")],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
    ))
}
