use crate::helpers::*;
use crate::ids::BADGEY_MALICIOUS_GLITCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Badgey, Malicious Glitch: Whenever Badgey becomes tapped, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BADGEY_MALICIOUS_GLITCH,
        "Badgey, Malicious Glitch",
        "{3}{B}",
        &["Illusion", "Horror"],
        4,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            drain(1),
        )
        .with_text(
            "Whenever Badgey becomes tapped, each opponent loses 1 life and you gain 1 life.",
        ),
    )
}
