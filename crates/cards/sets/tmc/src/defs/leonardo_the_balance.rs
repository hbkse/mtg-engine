use crate::helpers::*;
use crate::ids::LEONARDO_THE_BALANCE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Leonardo, the Balance: Whenever a token you control enters, you may put a +1/+1 counter on each creature you control. Do this only once each turn.
// {W}{U}{B}{R}{G}: Creatures you control gain menace, trample, and lifelink until end of turn.
// Partner—Character select (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONARDO_THE_BALANCE,
        "Leonardo, the Balance",
        "{3}{W}",
        &["Mutant", "Ninja", "Turtle"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        // Rule 603.2h: it doesn't trigger once the counters were put this
        // turn.
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().token(true).you_control()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DoneOnceThisTurn,
                    plus_one_counter_on(Objects::Matching(creatures_you_control())),
                ])),
            },
        )
        .with_text("Whenever a token you control enters, you may put a +1/+1 counter on each creature you control. Do this only once each turn.")
        .do_only_once_each_turn(),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Menace),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Lifelink,
                ),
            ]),
        )
        .with_text("{W}{U}{B}{R}{G}: Creatures you control gain menace, trample, and lifelink until end of turn."),
    )
}
