use crate::helpers::*;
use crate::ids::THASSAS_ORACLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Thassa's Oracle: When this creature enters, look at the top X cards of your library, where X is your devotion to blue. Put up to one of them on top of your library and the rest on the bottom of your library in a random order. If X is greater than or equal to the number of cards in your library, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THASSAS_ORACLE,
        "Thassa's Oracle",
        "{U}{U}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::SetX(Amount::Devotion(vec![Color::Blue])),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::X),
                filter: ObjectFilter::card_in_library(),
                min: 0,
                max: 1,
                destination: CardDestination::TopOfLibrary,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::X),
                        Box::new(count(ObjectFilter::card_in_library().you_own())),
                    ),
                    n: 0,
                },
                Effect::win_the_game(),
            ),
        ]))
        .with_text("When this creature enters, look at the top X cards of your library, where X is your devotion to blue. Put up to one of them on top of your library and the rest on the bottom of your library in a random order. If X is greater than or equal to the number of cards in your library, you win the game."),
    )
}
