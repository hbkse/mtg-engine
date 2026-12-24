use crate::helpers::*;
use crate::ids::PHANTOM_CENTAUR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;

// Phantom Centaur: Protection from black
// This creature enters with three +1/+1 counters on it.
// If damage would be dealt to this creature, prevent that damage. Remove a +1/+1 counter from this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_CENTAUR,
        "Phantom Centaur",
        "{2}{G}{G}",
        &["Centaur", "Spirit"],
        2,
        0,
    )
    .with_ability(protection_from(Color::Black))
    .with_ability(enters_with_plus_one_counters(Amount::Fixed(3)))
    .with_ability(phantom_prevention())
}
