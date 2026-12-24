use crate::ids::ARROWS_OF_JUSTICE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Arrows of Justice: Arrows of Justice deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARROWS_OF_JUSTICE, "Arrows of Justice", "{2}{R/W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
