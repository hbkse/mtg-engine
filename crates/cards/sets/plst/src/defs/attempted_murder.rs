use crate::helpers::*;
use crate::ids::ATTEMPTED_MURDER;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Attempted Murder: Choose target creature. Roll X six-sided dice. For each even result, put two -1/-1 counters on that creature. For each odd result, create a 1/2 blue Bird creature token with flying named Storm Crow.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ATTEMPTED_MURDER, "Attempted Murder", "{X}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::roll_dice(Amount::X, 6),
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Scaled(
                    Box::new(Amount::dice_rolled(vec![EventPredicate::AmountEven])),
                    2,
                ),
            },
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("unf", token_ids::STORM_CROW),
                Amount::dice_rolled(vec![EventPredicate::Not(Box::new(
                    EventPredicate::AmountEven,
                ))]),
            ),
        ]),
    )
}
