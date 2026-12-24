use crate::helpers::*;
use crate::ids::VOLRATHS_SHAPESHIFTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Volrath's Shapeshifter: As long as the top card of your graveyard is a creature card, this creature has the full text of that card and has the text "{2}: Discard a card." (This creature has that card's name, mana cost, color, types, abilities, power, and toughness.)
// {2}: Discard a card.
pub fn card() -> CardDefinition {
    let discards = || {
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Discard {
                player: PlayerRef::Controller,
                count: Some(Amount::Fixed(1)),
            },
        )
        .with_text("{2}: Discard a card.")
    };
    CardDefinition::creature(
        VOLRATHS_SHAPESHIFTER,
        "Volrath's Shapeshifter",
        "{1}{U}{U}",
        &["Phyrexian", "Shapeshifter"],
        0,
        1,
    )
    .with_ability(Ability::Static(
        StaticAbility::HasFullTextOfTopGraveyardCard {
            filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            with: vec![discards()],
        },
    ))
    .with_ability(discards())
}
