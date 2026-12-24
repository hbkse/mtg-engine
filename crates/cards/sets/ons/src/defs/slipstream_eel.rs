use crate::helpers::*;
use crate::ids::SLIPSTREAM_EEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Slipstream Eel: This creature can't attack unless defending player controls an Island.
// Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIPSTREAM_EEL,
        "Slipstream Eel",
        "{5}{U}{U}",
        &["Fish", "Beast"],
        6,
        6,
    )
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::cant_attack_unless_defending_player_controls(of_type("Island")),
    ))
    .with_ability(Ability::cycling("{1}{U}"))
}
