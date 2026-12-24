use crate::helpers::*;
use crate::ids::MARTYRS_CAUSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Martyr's Cause: Sacrifice a creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MARTYRS_CAUSE, "Martyr's Cause", "{2}{W}")
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(creatures_you_control())], vec![TargetSpec::any_target()], DamageShield::to(DamageTo::Target(0)).next_time().from_chosen_source(ObjectFilter::permanent())).with_text("Sacrifice a creature: The next time a source of your choice would deal damage to any target this turn, prevent that damage."))
}
