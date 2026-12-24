use crate::helpers::*;
use crate::ids::RULIK_MONS_WARREN_CHIEF;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Rulik Mons, Warren Chief: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever Rulik Mons attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you didn't put a card onto the battlefield this way, create a 1/1 red Goblin creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RULIK_MONS_WARREN_CHIEF,
        "Rulik Mons, Warren Chief",
        "{1}{R}{G}{G}",
        &["Goblin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(1),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                min: 0,
                max: 1,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::named("taken"),
                    n: 0,
                },
                Effect::create_tokens(token("dmu", token_ids::GOBLIN_1_1_RED), 1),
            ),
        ]))
        .with_text("Whenever Rulik Mons attacks, look at the top card of your library. If it's a land card, you may put it onto the battlefield tapped. If you didn't put a card onto the battlefield this way, create a 1/1 red Goblin creature token."),
    )
}
