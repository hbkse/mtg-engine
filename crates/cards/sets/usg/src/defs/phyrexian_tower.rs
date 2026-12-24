use crate::helpers::*;
use crate::ids::PHYREXIAN_TOWER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Phyrexian Tower: {T}: Add {C}.
// {T}, Sacrifice a creature: Add {B}{B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(PHYREXIAN_TOWER, "Phyrexian Tower")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeMatching(creatures_you_control())],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Black, ManaType::Black])),
        ))
}
