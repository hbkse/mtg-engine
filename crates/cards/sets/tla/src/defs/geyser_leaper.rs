use crate::ids::GEYSER_LEAPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Geyser Leaper: Flying
// Waterbend {4}: Draw a card, then discard a card. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    let discard_a_card = || Effect::Discard {
        player: PlayerRef::Controller,
        count: Some(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        GEYSER_LEAPER,
        "Geyser Leaper",
        "{4}{U}",
        &["Human", "Warrior", "Ally"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::waterbend("{4}")],
            vec![],
            Effect::seq(vec![Effect::draw(1), discard_a_card()]),
        )
        .with_text("Waterbend {4}: Draw a card, then discard a card."),
    )
}
