use crate::helpers::*;
use crate::ids::TRIUMPH_OF_SAINT_KATHERINE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Triumph of Saint Katherine: Lifelink
// Praesidium Protectiva — When this creature is put into your graveyard from the battlefield, exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile and put it back on top of your library.
// Miracle {1}{W} (You may cast this card for its miracle cost when you draw it if it's the first card you drew this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRIUMPH_OF_SAINT_KATHERINE,
        "Triumph of Saint Katherine",
        "{4}{W}",
        &["Human", "Warrior"],
        5,
        5,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            // Your graveyard: you own it as well as control the ability.
            Trigger::dies(ObjectFilter::attached_self().you_own()),
            vec![],
            // The rulings: with fewer than six cards in the library, or this card gone from the graveyard, nothing happens.
            Effect::when(
                Condition::All(vec![
                    Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_library().you_own()),
                        n: 6,
                    },
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::card_in_graveyard().you_own(),
                    },
                ]),
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::Triggering).named("exiled"),
                    Effect::ExileFaceDown(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(6)),
                    })
                    .joining("exiled"),
                    // Rule 406.3: the order of the shuffled pile, which the library keeps, is known to nobody.
                    Effect::ShufflePile(Objects::named("exiled")).named("pile"),
                    Effect::PutIntoLibrary {
                        what: Objects::named("pile"),
                        position: LibraryPosition::Top,
                    },
                ]),
            ),
        )
        .with_text("Praesidium Protectiva — When this creature is put into your graveyard from the battlefield, exile it and the top six cards of your library in a face-down pile. If you do, shuffle that pile and put it back on top of your library."),
    )
    .with_ability(Ability::miracle("{1}{W}"))
}
