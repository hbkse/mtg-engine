use crate::helpers::*;
use crate::ids::KROSAN_VORINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Krosan Vorine: Provoke (Whenever this creature attacks, you may have target creature defending player controls untap and block it if able.)
// This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROSAN_VORINE,
        "Krosan Vorine",
        "{3}{G}",
        &["Cat", "Beast"],
        3,
        2,
    )
    .with_ability(Ability::provoke())
    .with_ability(restricted(
        ObjectFilter::attached_self(),
        Restriction::MaxBlockers(1),
    ))
}
