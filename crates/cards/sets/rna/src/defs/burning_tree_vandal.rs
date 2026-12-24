use crate::ids::BURNING_TREE_VANDAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};

// Burning-Tree Vandal: Riot (This creature enters with your choice of a +1/+1 counter or haste.)
// Whenever this creature attacks, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNING_TREE_VANDAL,
        "Burning-Tree Vandal",
        "{2}{R}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_ability(Ability::riot())
    .with_ability(
        Ability::when_attacks(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Discard { count: 1 },
            then: Some(Box::new(Effect::draw(1))),
            otherwise: None,
        })
        .with_text(
            "Whenever this creature attacks, you may discard a card. If you do, draw a card.",
        ),
    )
}
