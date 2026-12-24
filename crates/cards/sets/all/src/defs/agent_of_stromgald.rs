use crate::helpers::*;
use crate::ids::AGENT_OF_STROMGALD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Agent of Stromgald: {R}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AGENT_OF_STROMGALD,
        "Agent of Stromgald",
        "{R}",
        &["Human", "Knight"],
        1,
        1,
    )
    .with_ability(mana_ability(
        vec![mana("{R}")],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Black])),
    ))
}
