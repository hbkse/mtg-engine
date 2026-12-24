use crate::helpers::*;
use crate::ids::SISAYS_RING;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Sisay's Ring: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SISAYS_RING, "Sisay's Ring", "{4}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
    ))
}
