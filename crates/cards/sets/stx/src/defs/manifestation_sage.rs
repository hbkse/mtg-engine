use crate::helpers::*;
use crate::ids::MANIFESTATION_SAGE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Manifestation Sage: When this creature enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MANIFESTATION_SAGE,
        "Manifestation Sage",
        "{G/U}{G/U}{G/U}{G/U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::create_tokens(token("stx", token_ids::FRACTAL), 1).named("created"),
            Effect::PutCounters {
                on: Objects::named("created"),
                counter: CounterKind::PlusOnePlusOne,
                count: count(ObjectFilter::card_in_hand().you_own()),
            },
        ]))
        .with_text("When this creature enters, create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the number of cards in your hand."),
    )
}
