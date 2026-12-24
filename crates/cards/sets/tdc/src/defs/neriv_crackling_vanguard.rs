use crate::helpers::*;
use crate::ids::NERIV_CRACKLING_VANGUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Neriv, Crackling Vanguard: Flying, deathtouch
// When Neriv enters, create two 1/1 red Goblin creature tokens.
// Whenever Neriv attacks, exile a number of cards from the top of your library equal to the number of differently named tokens you control. During any turn you attacked with a commander, you may play those cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NERIV_CRACKLING_VANGUARD, "Neriv, Crackling Vanguard", "{2}{R}{W}{B}", &["Spirit", "Dragon"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("tdm", token_ids::GOBLIN_1_1_RED),
                2,
            ))
            .with_text("When Neriv enters, create two 1/1 red Goblin creature tokens."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::permanent().token(true).you_control(),
                            ),
                            what: Aggregate::DistinctNames,
                        }),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: false,
                        terms: PlayTerms {
                            // Rules 601.3, 903.3: only during a turn you
                            // attacked with a commander, whosever it is.
                            condition: Some(Condition::happened_this_turn(
                                EventFilter::attacked(Who::You)
                                    .object(ObjectFilter::creature().commander()),
                            )),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("Whenever Neriv attacks, exile a number of cards from the top of your library equal to the number of differently named tokens you control. During any turn you attacked with a commander, you may play those cards."),
        )
}
