use crate::helpers::*;
use crate::ids::WELCOME_TO_SWEETTOOTH;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Welcome to Sweettooth: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 white Human creature token.
// II — Create a Food token.
// III — Put X +1/+1 counters on target creature you control, where X is one plus the number of Foods you control.
pub fn card() -> CardDefinition {
    CardDefinition::saga(WELCOME_TO_SWEETTOOTH, "Welcome to Sweettooth", "{1}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("woe", token_ids::HUMAN_1_1_WHITE), 1),
            )
            .with_text("I — Create a 1/1 white Human creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens(token("woe", token_ids::FOOD), 1),
            )
            .with_text("II — Create a Food token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creatures_you_control())],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Plus(
                        Box::new(count(ObjectFilter::permanent().subtype("Food").you_control())),
                        1,
                    ),
                },
            )
            .with_text("III — Put X +1/+1 counters on target creature you control, where X is one plus the number of Foods you control."),
        )
}
