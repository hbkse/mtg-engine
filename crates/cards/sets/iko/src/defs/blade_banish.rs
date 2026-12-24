use crate::ids::BLADE_BANISH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blade Banish: Exile target creature with power 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLADE_BANISH, "Blade Banish", "{3}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
        Effect::exile(Objects::Target(0)),
    )
}
