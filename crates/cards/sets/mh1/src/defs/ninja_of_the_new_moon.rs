use crate::ids::NINJA_OF_THE_NEW_MOON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Ninja of the New Moon: Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NINJA_OF_THE_NEW_MOON,
        "Ninja of the New Moon",
        "{3}{B}{B}",
        &["Spirit", "Ninja"],
        6,
        3,
    )
    .with_ability(Ability::ninjutsu("{3}{B}"))
}
