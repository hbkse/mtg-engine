use crate::ids::KIORA_SOVEREIGN_OF_THE_DEEP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Kiora, Sovereign of the Deep: Vigilance, ward {3}
// Whenever you cast a Kraken, Leviathan, Octopus, or Serpent spell from your hand, look at the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value less than X from among them without paying its mana cost. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KIORA_SOVEREIGN_OF_THE_DEEP,
        "Kiora, Sovereign of the Deep",
        "{3}{G}{U}",
        &["Merfolk", "Noble"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .subtype("Kraken")
                    .subtype("Leviathan")
                    .subtype("Octopus")
                    .subtype("Serpent")
                    .cast_from_hand(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::SetX(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaValue,
                }),
                // Rule 401.5: look at the top X cards; the spell must have
                // mana value less than X.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    // Look at them (they stay on top until one is cast).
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
                        count: Box::new(Amount::X),
                    },
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // The spell's mana value, as cast (601.3, 716.3).
                    spell_max_mana_value: Some(Amount::Plus(Box::new(Amount::X), -1)),
                    spells: None,
                }.named("cast"),
                // "The rest": the looked-at cards still on top of the library
                // (the one cast, if any, left it).
                Effect::PutIntoLibrary {
                    what: Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Minus(
                            Box::new(Amount::X),
                            Box::new(Amount::named("cast")),
                        )),
                    },
                    position: LibraryPosition::BottomInRandomOrder,
                },
            ]),
        )
        .with_text("Whenever you cast a Kraken, Leviathan, Octopus, or Serpent spell from your hand, look at the top X cards of your library, where X is that spell's mana value. You may cast a spell with mana value less than X from among them without paying its mana cost. Put the rest on the bottom of your library in a random order."),
    )
}
