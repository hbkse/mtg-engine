use crate::helpers::*;
use crate::ids::UR_GOLEMS_EYE;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Ur-Golem's Eye: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(UR_GOLEMS_EYE, "Ur-Golem's Eye", "{4}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
    ))
}
