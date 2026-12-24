use crate::helpers::*;
use crate::ids::THRORS_MAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Thrór's Map: When Thrór's Map enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// {2}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRORS_MAP, "Thrór's Map", "{2}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::basic_land_card_in_library(),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            })
            .with_text("When Thrór's Map enters, search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}"), Cost::Tap], vec![], loot())
                .with_text("{2}, {T}: Draw a card, then discard a card."),
        )
}
