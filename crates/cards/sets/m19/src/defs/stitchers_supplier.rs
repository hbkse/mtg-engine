use crate::ids::STITCHERS_SUPPLIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Stitcher's Supplier: When this creature enters or dies, mill three cards. (Put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STITCHERS_SUPPLIER,
        "Stitcher's Supplier",
        "{B}",
        &["Zombie"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_dies()]),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters or dies, mill three cards."),
    )
}
