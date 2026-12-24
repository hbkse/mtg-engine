use crate::helpers::*;
use crate::ids::FREE_BORG_REVOLUTIONARIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};

// Free Borg Revolutionaries: When this creature enters, creatures you control get +1/+1 until end of turn.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FREE_BORG_REVOLUTIONARIES,
        "Free Borg Revolutionaries",
        "{3}{W}{W}",
        &["Borg", "Rebel"],
        4,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(pump_team(1, 1)).with_text(
            "When this creature enters, creatures you control get +1/+1 until end of turn.",
        ),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
