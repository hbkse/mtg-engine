use crate::ids::WALK_THE_PLANK;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Walk the Plank: Destroy target non-Merfolk creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WALK_THE_PLANK, "Walk the Plank", "{B}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_subtype("Merfolk"),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
