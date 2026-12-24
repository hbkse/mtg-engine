use crate::helpers::*;
use crate::ids::LAST_LAUGH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Last Laugh: Whenever a permanent other than this enchantment is put into a graveyard from the battlefield, this enchantment deals 1 damage to each creature and each player.
// When no creatures are on the battlefield, sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LAST_LAUGH, "Last Laugh", "{2}{B}{B}")
    .with_ability(Ability::triggered(Trigger::put_into_graveyard_from(ObjectFilter::permanent().other(), FilterZone::Battlefield), vec![], damage_each_creature_and_player(ObjectFilter::creature(), 1)).with_text("Whenever a permanent other than this enchantment is put into a graveyard from the battlefield, this enchantment deals 1 damage to each creature and each player."))
    // Rule 603.8: a state trigger.
    .with_ability(Ability::triggered(Trigger::State(Condition::Not(Box::new(one_exists(ObjectFilter::creature())))), vec![], Effect::sacrifice(Objects::This)).with_text("When no creatures are on the battlefield, sacrifice this enchantment."))
}
