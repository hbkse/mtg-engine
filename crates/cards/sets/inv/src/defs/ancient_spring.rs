use crate::helpers::*;
use crate::ids::ANCIENT_SPRING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Ancient Spring: This land enters tapped.
// {T}: Add {U}.
// {T}, Sacrifice this land: Add {W}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ANCIENT_SPRING, "Ancient Spring")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![White, Black])),
        ))
}
