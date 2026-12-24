use crate::helpers::*;
use crate::ids::DWARVEN_RUINS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Dwarven Ruins: This land enters tapped.
// {T}: Add {R}.
// {T}, Sacrifice this land: Add {R}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(DWARVEN_RUINS, "Dwarven Ruins")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Red))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Red, Red])),
        ))
}
