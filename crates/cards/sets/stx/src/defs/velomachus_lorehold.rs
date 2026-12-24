use crate::ids::VELOMACHUS_LOREHOLD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Velomachus Lorehold: Flying, vigilance, haste
// Whenever Velomachus Lorehold attacks, look at the top seven cards of your library. You may cast an instant or sorcery spell with mana value less than or equal to Velomachus Lorehold's power from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VELOMACHUS_LOREHOLD,
        "Velomachus Lorehold",
        "{5}{R}{W}",
        &["Elder", "Dragon"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                // Look at the top seven (they stay on top until one is cast).
                filter: ObjectFilter::card_in_library(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::CastIfAble {
less: 0,
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(7)),
                },
                player: PlayerRef::Controller,
                free: true,
                optional: true,
                exiled_instead_of_graveyard: false,
                cost: None,
                any_mana: false,
                transformed: false,
                face_down: false,
                // "An instant or sorcery spell with mana value ...": the
                // spell as cast (601.3, 716.3), not the card.
                spell_max_mana_value: None,
                spells: Some(
                    ObjectFilter::spell()
                        .any_type(&[CardType::Instant, CardType::Sorcery])
                        .max_mana_value_amount(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                ),
            }.named("cast"),
            // "The rest": the looked-at cards still on top of the library
            // (the one cast, if any, left it).
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Minus(
                        Box::new(Amount::Fixed(7)),
                        Box::new(Amount::named("cast")),
                    )),
                },
                position: LibraryPosition::BottomInRandomOrder,
            },
        ]))
        .with_text("Whenever Velomachus Lorehold attacks, look at the top seven cards of your library. You may cast an instant or sorcery spell with mana value less than or equal to Velomachus Lorehold's power from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."),
    )
}
