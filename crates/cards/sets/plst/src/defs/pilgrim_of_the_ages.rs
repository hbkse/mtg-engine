use crate::helpers::*;
use crate::ids::PILGRIM_OF_THE_AGES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pilgrim of the Ages: When this creature enters, you may search your library for a basic Plains card, reveal it, put it into your hand, then shuffle.
// {6}: Return this card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILGRIM_OF_THE_AGES,
        "Pilgrim of the Ages",
        "{2}{W}",
        &["Spirit"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(
                ObjectFilter::basic_land_card_in_library().subtype("Plains"),
                1,
                CardDestination::Hand,
            )),
        })
        .with_text("When this creature enters, you may search your library for a basic Plains card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(graveyard_ability(
        vec![mana("{6}")],
        Effect::ReturnToHand(Objects::This),
        None,
        "{6}: Return this card from your graveyard to your hand.",
    ))
}
