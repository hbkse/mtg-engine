use crate::helpers::*;
use crate::ids::RECKLESS_BARBARIAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Reckless Barbarian: Sacrifice this creature: Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RECKLESS_BARBARIAN,
        "Reckless Barbarian",
        "{1}{R}",
        &["Dragon", "Barbarian"],
        2,
        2,
    )
    .with_ability(mana_ability(
        vec![Cost::SacrificeThis],
        Effect::produce(ManaProduce::Fixed(vec![ManaType::Red, ManaType::Red])),
    ))
}
