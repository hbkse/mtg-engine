use crate::helpers::*;
use crate::ids::TOMB_ROBBER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tomb Robber: Menace
// {1}, Discard a card: This creature explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOMB_ROBBER,
        "Tomb Robber",
        "{2}{B}",
        &["Human", "Pirate"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::DiscardCard],
            vec![],
            Effect::explore(),
        )
        .with_text("{1}, Discard a card: This creature explores."),
    )
}
