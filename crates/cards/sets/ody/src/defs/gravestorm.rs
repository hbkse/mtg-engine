use crate::helpers::*;
use crate::ids::GRAVESTORM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gravestorm: At the beginning of your upkeep, target opponent may exile a card from their graveyard. If that player doesn't, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GRAVESTORM, "Gravestorm", "{B}{B}{B}")
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::opponent()], unless_paid(PlayerRef::Target(0), exiling_cards(PlayerRef::Target(0), ObjectFilter::card_in_graveyard().controlled_by_target(0), 1), may(Effect::draw(1)))).with_text("At the beginning of your upkeep, target opponent may exile a card from their graveyard. If that player doesn't, you may draw a card."))
}
