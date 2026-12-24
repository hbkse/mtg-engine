use crate::helpers::*;
use crate::ids::THRAN_DYNAMO;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Thran Dynamo: {T}: Add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_DYNAMO, "Thran Dynamo", "{4}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Colorless,
            ManaType::Colorless,
            ManaType::Colorless,
        ])),
    ))
}
