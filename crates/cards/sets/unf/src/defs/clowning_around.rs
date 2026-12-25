use crate::helpers::*;
use crate::ids::CLOWNING_AROUND;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Clowning Around: Create two 1/1 white Clown Robot artifact creature tokens, then roll a six-sided die. If the result is equal to or less than the number of Robots you control, create a 1/1 white Clown Robot artifact creature token.
pub fn card() -> CardDefinition {
    let robots = || token("unf", token_ids::CLOWN_ROBOT);
    CardDefinition::sorcery(CLOWNING_AROUND, "Clowning Around", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(robots(), 2),
            Effect::roll_die(6, vec![]).named("result"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(count(
                            ObjectFilter::permanent().subtype("Robot").you_control(),
                        )),
                        Box::new(Amount::named("result")),
                    ),
                    n: 0,
                },
                Effect::create_tokens(robots(), 1),
            ),
        ]),
    )
}
