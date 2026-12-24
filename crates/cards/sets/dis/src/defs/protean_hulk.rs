use crate::ids::PROTEAN_HULK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, Together};

// Protean Hulk: When this creature dies, search your library for any number of creature cards with total mana value 6 or less, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROTEAN_HULK,
        "Protean Hulk",
        "{5}{G}{G}",
        &["Beast"],
        6,
        6,
    )
    .with_ability(
        Ability::when_dies(Effect::Search {
            shuffle: true,
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
            max: Amount::Fixed(i32::MAX),
            together: vec![Together::TotalManaValueAtMost(Amount::Fixed(6))],
            destination: CardDestination::Battlefield,
        })
        .with_text("When this creature dies, search your library for any number of creature cards with total mana value 6 or less, put them onto the battlefield, then shuffle."),
    )
}
