use crate::helpers::*;
use crate::ids::FAMISHED_GHOUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Famished Ghoul: {1}{B}, Sacrifice this creature: Exile up to two target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAMISHED_GHOUL, "Famished Ghoul", "{3}{B}", &["Zombie"], 3, 2)
    .with_ability(Ability::activated(vec![mana("{1}{B}"), Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(), TargetSpec::object(ObjectFilter::card_in_graveyard()).optional().same_zone_as(0)], Effect::exile(Objects::EachTarget)).with_text("{1}{B}, Sacrifice this creature: Exile up to two target cards from a single graveyard."))
}
