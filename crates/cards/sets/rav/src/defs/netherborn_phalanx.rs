use crate::helpers::*;
use crate::ids::NETHERBORN_PHALANX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Netherborn Phalanx: When this creature enters, each opponent loses 1 life for each creature they control.
// Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETHERBORN_PHALANX,
        "Netherborn Phalanx",
        "{5}{B}",
        &["Horror"],
        2,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::LoseLife {
            player: PlayerRef::EachOpponent,
            // "Each creature they control": counted for each opponent.
            amount: count(opponents_creatures()),
        })
        .with_text(
            "When this creature enters, each opponent loses 1 life for each creature they control.",
        ),
    )
    .with_ability(Ability::transmute("{1}{B}{B}"))
}
