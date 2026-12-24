use crate::helpers::*;
use crate::ids::MALEVOLENT_AWAKENING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malevolent Awakening: {1}{B}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MALEVOLENT_AWAKENING, "Malevolent Awakening", "{1}{B}{B}")
    .with_ability(Ability::activated(vec![mana("{1}{B}{B}"), Cost::SacrificeMatching(ObjectFilter::creature())], vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::ReturnToHand(Objects::Target(0))).with_text("{1}{B}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand."))
}
