use crate::ids::SMOTHER;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Smother: Destroy target creature with mana value 3 or less. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SMOTHER, "Smother", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value(3),
        )],
        Effect::destroy_no_regeneration(Objects::Target(0)),
    )
}
