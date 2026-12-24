use crate::helpers::*;
use crate::ids::RUINS_OF_TROKAIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Ruins of Trokair: This land enters tapped.
// {T}: Add {W}.
// {T}, Sacrifice this land: Add {W}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(RUINS_OF_TROKAIR, "Ruins of Trokair")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(White))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![White, White])),
        ))
}
