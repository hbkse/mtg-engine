use crate::helpers::*;
use crate::ids::TINDER_FARM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Tinder Farm: This land enters tapped.
// {T}: Add {G}.
// {T}, Sacrifice this land: Add {R}{W}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TINDER_FARM, "Tinder Farm")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Green))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Red, White])),
        ))
}
