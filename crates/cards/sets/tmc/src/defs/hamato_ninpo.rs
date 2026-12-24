use crate::ids::HAMATO_NINPO;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hamato Ninpō: Hamato Ninpō deals 4 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HAMATO_NINPO, "Hamato Ninpō", "{1}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
        Effect::damage(4, 0),
    )
}
