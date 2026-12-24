use crate::helpers::*;
use crate::ids::ASHNODS_ALTAR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;

// Ashnod's Altar: Sacrifice a creature: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASHNODS_ALTAR, "Ashnod's Altar", "{3}").with_ability(mana_ability(
        vec![Cost::SacrificeMatching(creatures_you_control())],
        Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless])),
    ))
}
