use crate::helpers::*;
use crate::ids::THE_SPOT_LIVING_PORTAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// The Spot, Living Portal: When The Spot enters, exile up to one target nonland permanent and up to one target nonland permanent card from a graveyard.
// When The Spot dies, put him on the bottom of his owner's library. If you do, return the exiled cards to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_SPOT_LIVING_PORTAL,
        "The Spot, Living Portal",
        "{3}{W}{B}",
        &["Human", "Scientist", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(nonland_permanent()).optional(),
                TargetSpec::object(
                    permanent_card(FilterZone::Graveyard).not_type(CardType::Land),
                )
                .optional(),
            ],
            // Rules 607.1, 607.2a: exiled "with" The Spot, for its dies
            // ability's "the exiled cards".
            Effect::ExileWithSource(Objects::EachTarget),
        )
        .with_text("When The Spot enters, exile up to one target nonland permanent and up to one target nonland permanent card from a graveyard."),
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            // If the card has left the graveyard, nothing moves.
            Effect::PutIntoLibrary {
                what: Objects::Triggering,
                position: LibraryPosition::Bottom,
            }.named("put away"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("put away"),
                    n: 1,
                },
                Effect::ReturnToHand(Objects::ExiledWithThis),
            ),
        ]))
        .with_text("When The Spot dies, put him on the bottom of his owner's library. If you do, return the exiled cards to their owners' hands."),
    )
}
