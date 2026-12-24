use crate::ids::EXPENDABLE_TROOPS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Expendable Troops: {T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EXPENDABLE_TROOPS, "Expendable Troops", "{1}{W}", &["Human", "Soldier"], 2, 1)
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().in_combat())], Effect::damage(2, 0)).with_text("{T}, Sacrifice this creature: It deals 2 damage to target attacking or blocking creature."))
}
