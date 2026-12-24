use crate::helpers::*;
use crate::ids::PHANTOM_FLOCK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Phantom Flock: Flying
// This creature enters with three +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_FLOCK,
        "Phantom Flock",
        "{3}{W}{W}",
        &["Bird", "Soldier", "Spirit"],
        0,
        0,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(3)))
    .with_ability(phantom_prevention())
}
