use crate::helpers::*;
use crate::ids::PROTECTION_MAGIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Protection Magic: Put a shield counter on each of up to three target creatures. (If a creature with a shield counter would be dealt damage or destroyed, remove a shield counter from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROTECTION_MAGIC, "Protection Magic", "{1}{W}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
        put_counters(Objects::EachTarget, CounterKind::shield(), 1),
    )
}
