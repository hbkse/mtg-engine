use crate::ids::WOODLAND_BELLOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Woodland Bellower: When this creature enters, you may search your library for a nonlegendary green creature card with mana value 3 or less, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_BELLOWER,
        "Woodland Bellower",
        "{4}{G}{G}",
        &["Beast"],
        6,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Creature)
                    .not_supertype(Supertype::Legendary)
                    .color(Color::Green)
                    .max_mana_value(3),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Battlefield,
            }),
        })
        .with_text("When this creature enters, you may search your library for a nonlegendary green creature card with mana value 3 or less, put it onto the battlefield, then shuffle."),
    )
}
