use crate::helpers::*;
use crate::ids::SULFUR_VENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Sulfur Vent: This land enters tapped.
// {T}: Add {B}.
// {T}, Sacrifice this land: Add {U}{R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SULFUR_VENT, "Sulfur Vent")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Blue, Red])),
        ))
}
