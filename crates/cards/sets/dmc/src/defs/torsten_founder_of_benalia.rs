use crate::helpers::*;
use crate::ids::TORSTEN_FOUNDER_OF_BENALIA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Torsten, Founder of Benalia: When Torsten enters, reveal the top seven cards of your library. Put any number of creature and/or land cards from among them into your hand and the rest on the bottom of your library in a random order.
// When Torsten dies, create seven 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORSTEN_FOUNDER_OF_BENALIA,
        "Torsten, Founder of Benalia",
        "{5}{G}{W}",
        &["Human", "Soldier"],
        7,
        7,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::reveal_top(Amount::Fixed(7)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library()
                    .any_type(&[CardType::Creature, CardType::Land]),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]))
        .with_text("When Torsten enters, reveal the top seven cards of your library. Put any number of creature and/or land cards from among them into your hand and the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 7),
        )
        .with_text("When Torsten dies, create seven 1/1 white Soldier creature tokens."),
    )
}
