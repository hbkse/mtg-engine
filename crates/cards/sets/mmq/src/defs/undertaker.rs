use crate::helpers::*;
use crate::ids::UNDERTAKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Undertaker: {B}, {T}, Discard a card: Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERTAKER,
        "Undertaker",
        "{1}{B}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{B}, {T}, Discard a card: Return target creature card from your graveyard to your hand."),
    )
}
