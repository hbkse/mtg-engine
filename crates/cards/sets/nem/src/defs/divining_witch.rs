use crate::helpers::*;
use crate::ids::DIVINING_WITCH;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Divining Witch: {1}{B}, {T}, Discard a card: Choose a card name. Exile the top six cards of your library, then reveal cards from the top of your library until you reveal a card with the chosen name. Put that card into your hand and exile all other cards revealed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIVINING_WITCH,
        "Divining Witch",
        "{1}{B}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(6)),
                }),
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().chosen_name(),
                    destination: CardDestination::Hand,
                    rest: RestDestination::Exile,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("{1}{B}, {T}, Discard a card: Choose a card name. Exile the top six cards of your library, then reveal cards from the top of your library until you reveal a card with the chosen name. Put that card into your hand and exile all other cards revealed this way."),
    )
}
