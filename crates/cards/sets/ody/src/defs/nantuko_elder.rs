use crate::helpers::*;
use crate::ids::NANTUKO_ELDER;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Nantuko Elder: {T}: Add {C}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANTUKO_ELDER,
        "Nantuko Elder",
        "{2}{G}",
        &["Insect", "Druid"],
        1,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            ManaType::Green,
        ])),
    ))
}
