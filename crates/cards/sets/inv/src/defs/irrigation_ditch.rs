use crate::helpers::*;
use crate::ids::IRRIGATION_DITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Irrigation Ditch: This land enters tapped.
// {T}: Add {W}.
// {T}, Sacrifice this land: Add {G}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(IRRIGATION_DITCH, "Irrigation Ditch")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Green, Blue])),
        ))
}
