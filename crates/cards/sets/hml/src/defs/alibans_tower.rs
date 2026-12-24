use crate::ids::ALIBANS_TOWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aliban's Tower: Target blocking creature gets +3/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALIBANS_TOWER, "Aliban's Tower", "{1}{R}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
        Effect::pump(Objects::Target(0), 3, 1),
    )
}
