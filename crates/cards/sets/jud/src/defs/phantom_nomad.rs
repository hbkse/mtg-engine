use crate::helpers::*;
use crate::ids::PHANTOM_NOMAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Phantom Nomad: This creature enters with two +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_NOMAD,
        "Phantom Nomad",
        "{1}{W}",
        &["Spirit", "Nomad"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(2)))
    .with_ability(phantom_prevention())
}
