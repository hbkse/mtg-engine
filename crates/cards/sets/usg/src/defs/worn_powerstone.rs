use crate::helpers::*;
use crate::ids::WORN_POWERSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Worn Powerstone: This artifact enters tapped.
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WORN_POWERSTONE, "Worn Powerstone", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        ))
}
