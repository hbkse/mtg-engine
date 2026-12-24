use crate::helpers::*;
use crate::ids::SPARK_MAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Spark Mage: Whenever this creature deals combat damage to a player, you may have this creature deal 1 damage to target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPARK_MAGE, "Spark Mage", "{R}", &["Dwarf", "Wizard"], 1, 1)
    .with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![TargetSpec::object(ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer))], may(Effect::damage(1, 0))).with_text("Whenever this creature deals combat damage to a player, you may have this creature deal 1 damage to target creature that player controls."))
}
