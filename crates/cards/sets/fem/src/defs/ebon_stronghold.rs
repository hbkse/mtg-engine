use crate::helpers::*;
use crate::ids::EBON_STRONGHOLD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Ebon Stronghold: This land enters tapped.
// {T}: Add {B}.
// {T}, Sacrifice this land: Add {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(EBON_STRONGHOLD, "Ebon Stronghold")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Black, Black])),
        ))
}
