use crate::helpers::*;
use crate::ids::SOVEREIGN_OKINEC_AHAU;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Sovereign Okinec Ahau: Ward {2}
// Whenever Sovereign Okinec Ahau attacks, for each creature you control with power greater than that creature's base power, put a number of +1/+1 counters on that creature equal to the difference.
pub fn card() -> CardDefinition {
    let that = |what| Amount::Quantity {
        of: Objects::Affected,
        what,
    };
    CardDefinition::creature(
        SOVEREIGN_OKINEC_AHAU,
        "Sovereign Okinec Ahau",
        "{2}{G}{W}",
        &["Cat", "Noble"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::ward("{2}", 0))
    // Rules 608.2h / 208.4b: each creature's number with it as "that
    // creature", all computed before any counter is put.
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PutCounters {
                on: Objects::Matching(creatures_you_control().power_above_base()),
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Minus(
                    Box::new(that(Quantity::Power)),
                    Box::new(that(Quantity::BasePower)),
                ),
            },
        )
        .with_text("Whenever Sovereign Okinec Ahau attacks, for each creature you control with power greater than that creature's base power, put a number of +1/+1 counters on that creature equal to the difference."),
    )
}
