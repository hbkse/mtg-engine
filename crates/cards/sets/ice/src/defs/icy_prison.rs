use crate::helpers::*;
use crate::ids::ICY_PRISON;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Icy Prison: When this enchantment enters, exile target creature.
// At the beginning of your upkeep, sacrifice this enchantment unless any player pays {3}.
// When this enchantment leaves the battlefield, return the exiled card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ICY_PRISON,"Icy Prison","{U}{U}")
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature()], Effect::ExileWithSource(Objects::Target(0))).with_text("When this enchantment enters, exile target creature."))
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], unless_any_player_pays(cost("{3}"), Effect::sacrifice(Objects::This))).with_text("At the beginning of your upkeep, sacrifice this enchantment unless any player pays {3}."))
.with_ability(
// Rule 607.2a: linked to the first ability.
Ability::triggered(Trigger::this_leaves(), vec![], Effect::PutOntoBattlefield { what: Objects::ExiledWithThis, owner_controls: true, under: None, attached_to: None, tapped: false, counters: vec![] }).with_text("When this enchantment leaves the battlefield, return the exiled card to the battlefield under its owner's control."))
}
