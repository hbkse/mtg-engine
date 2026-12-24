use crate::helpers::*;
use crate::ids::IGNIS_SCIENTIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ignis Scientia: When Ignis Scientia enters, look at the top six cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order.
// I've Come Up with a New Recipe! — {1}{G}{U}, {T}: Exile target card from a graveyard. If a creature card was exiled this way, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNIS_SCIENTIA,
        "Ignis Scientia",
        "{1}{G}{U}",
        &["Human", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(6),
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            min: 0,
            max: 1,
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        })
        .with_text("When Ignis Scientia enters, look at the top six cards of your library. You may put a land card from among them onto the battlefield tapped. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}{U}"), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .with_type(CardType::Creature),
                        ),
                        n: 1,
                    },
                    Effect::create_tokens(token("fin", token_ids::FOOD), 1),
                ),
            ]),
        )
        .with_text("I've Come Up with a New Recipe! — {1}{G}{U}, {T}: Exile target card from a graveyard. If a creature card was exiled this way, create a Food token."),
    )
}
