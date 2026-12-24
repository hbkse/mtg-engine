use crate::ids::CUT_DOWN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cut Down: Destroy target creature with total power and toughness 5 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUT_DOWN, "Cut Down", "{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_power_plus_toughness(5),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
