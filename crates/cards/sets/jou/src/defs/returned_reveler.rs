use crate::ids::RETURNED_REVELER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Returned Reveler: When this creature dies, each player mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RETURNED_REVELER,
        "Returned Reveler",
        "{1}{B}",
        &["Zombie", "Satyr"],
        1,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::Mill {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(3),
        })
        .with_text("When this creature dies, each player mills three cards."),
    )
}
