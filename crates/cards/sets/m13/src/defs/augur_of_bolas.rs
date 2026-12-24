use crate::ids::AUGUR_OF_BOLAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, LibraryPosition, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Augur of Bolas: When this creature enters, look at the top three cards of your library. You may reveal an instant or sorcery card from among them and put it into your hand. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AUGUR_OF_BOLAS,
        "Augur of Bolas",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Minus(
                        Box::new(Amount::Fixed(3)),
                        Box::new(Amount::named("taken")),
                    )),
                },
                position: LibraryPosition::BottomInAnyOrder,
            },
        ]))
        .with_text("When this creature enters, look at the top three cards of your library. You may reveal an instant or sorcery card from among them and put it into your hand. Put the rest on the bottom of your library in any order."),
    )
}
