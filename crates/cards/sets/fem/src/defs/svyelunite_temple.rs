use crate::helpers::*;
use crate::ids::SVYELUNITE_TEMPLE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;

// Svyelunite Temple: This land enters tapped.
// {T}: Add {U}.
// {T}, Sacrifice this land: Add {U}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(SVYELUNITE_TEMPLE, "Svyelunite Temple")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Blue))
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Fixed(vec![Blue, Blue])),
        ))
}
