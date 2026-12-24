use crate::helpers::*;
use crate::ids::WATERFRONT_BOUNCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Waterfront Bouncer: {U}, {T}, Discard a card: Return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WATERFRONT_BOUNCER,
        "Waterfront Bouncer",
        "{1}{U}",
        &["Merfolk", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{U}, {T}, Discard a card: Return target creature to its owner's hand."),
    )
}
