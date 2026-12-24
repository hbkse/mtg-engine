use crate::helpers::*;
use crate::ids::SOL_RING;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Sol Ring: {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SOL_RING, "Sol Ring", "{1}").with_ability(mana_ability(
        vec![Cost::Tap],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
    ))
}
