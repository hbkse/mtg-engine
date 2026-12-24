use crate::helpers::*;
use crate::ids::SPECTRAL_HUNT_CALLER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Spectral Hunt-Caller: {5}{G}: Creatures you control get +1/+1 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTRAL_HUNT_CALLER,
        "Spectral Hunt-Caller",
        "{4}{G}",
        &["Wolf", "Spirit"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{G}")],
            vec![],
            pump_and_grant(
                Objects::Matching(creatures_you_control()),
                1,
                1,
                Keyword::Trample,
            ),
        )
        .with_text("{5}{G}: Creatures you control get +1/+1 and gain trample until end of turn."),
    )
}
