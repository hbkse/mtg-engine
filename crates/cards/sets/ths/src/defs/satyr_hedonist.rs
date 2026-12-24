use crate::helpers::*;
use crate::ids::SATYR_HEDONIST;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Satyr Hedonist: {R}, Sacrifice this creature: Add {R}{R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SATYR_HEDONIST, "Satyr Hedonist", "{1}{G}", &["Satyr"], 2, 1)
        .with_ability(mana_ability(
            vec![mana("{R}"), Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Red,
                ManaType::Red,
                ManaType::Red,
            ])),
        ))
}
