use crate::ids::FAMISHED_WORLDSIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Famished Worldsire: Ward {3}
// Devour land 3 (As this creature enters, you may sacrifice any number of lands. It enters with three times that many +1/+1 counters on it.)
// When this creature enters, look at the top X cards of your library, where X is this creature's power. Put any number of land cards from among them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAMISHED_WORLDSIRE,
        "Famished Worldsire",
        "{5}{G}{G}{G}",
        &["Leviathan"],
        0,
        0,
    )
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(Ability::devour_quality(
        ObjectFilter::permanent().with_type(CardType::Land),
        3,
    ))
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibraryAmount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            min: 0,
            max: 999,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        })
        .with_text("When this creature enters, look at the top X cards of your library, where X is this creature's power. Put any number of land cards from among them onto the battlefield tapped, then shuffle."),
    )
}
