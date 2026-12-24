use crate::ids::FRIENDLY_TEDDY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Friendly Teddy: When this creature dies, each player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRIENDLY_TEDDY,
        "Friendly Teddy",
        "{2}",
        &["Bear", "Toy"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_dies(Effect::DrawCards {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(1),
        })
        .with_text("When this creature dies, each player draws a card."),
    )
}
