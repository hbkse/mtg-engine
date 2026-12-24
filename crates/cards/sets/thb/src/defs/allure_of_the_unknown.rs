use crate::ids::ALLURE_OF_THE_UNKNOWN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Allure of the Unknown: Reveal the top six cards of your library. An opponent exiles a nonland card from among them, then you put the rest into your hand. That opponent may cast the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ALLURE_OF_THE_UNKNOWN, "Allure of the Unknown", "{3}{B}{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 608.2c: the opponent exiles one, the rest go to your hand.
            Effect::reveal_top(Amount::Fixed(6)),
            Effect::ChooseCards {
                chooser: PlayerRef::EachOpponent,
                from: CardSource::TopOfLibraryOf {
                    of: PlayerRef::Controller,
                    count: 6,
                },
                filter: ObjectFilter::card_in_library().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Hand,
                together: vec![],
            }
            .named("taken"),
            Effect::may_cast(Objects::named("taken"), true).cast_by(PlayerRef::EachOpponent),
        ]),
    )
}
