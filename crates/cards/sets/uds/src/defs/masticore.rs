use crate::helpers::*;
use crate::ids::MASTICORE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Masticore: At the beginning of your upkeep, sacrifice this creature unless you discard a card.
// {2}: This creature deals 1 damage to target creature.
// {2}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTICORE, "Masticore", "{4}", &["Masticore"], 4, 4).also_type(CardType::Artifact)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Discard { count: 1 }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this creature unless you discard a card."))
.with_ability(Ability::activated(vec![mana("{2}")], vec![TargetSpec::creature()], Effect::damage(1, 0)).with_text("{2}: This creature deals 1 damage to target creature."))
.with_ability(Ability::activated(vec![mana("{2}")], vec![], Effect::regenerate(Objects::This)).with_text("{2}: Regenerate this creature."))
}
