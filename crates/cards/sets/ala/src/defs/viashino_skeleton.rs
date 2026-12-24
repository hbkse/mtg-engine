use crate::helpers::*;
use crate::ids::VIASHINO_SKELETON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Viashino Skeleton: {1}{B}, Discard a card: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SKELETON,
        "Viashino Skeleton",
        "{3}{R}",
        &["Lizard", "Skeleton"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::DiscardMatching(ObjectFilter::card_in_hand()),
            ],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{B}, Discard a card: Regenerate this creature."),
    )
}
