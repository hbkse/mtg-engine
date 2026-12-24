use crate::ids::REAVER_AMBUSH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reaver Ambush: Exile target creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REAVER_AMBUSH, "Reaver Ambush", "{2}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().max_power(3))],
        Effect::exile(Objects::Target(0)),
    )
}
