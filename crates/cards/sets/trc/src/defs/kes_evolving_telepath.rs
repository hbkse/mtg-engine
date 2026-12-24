use crate::helpers::*;
use crate::ids::KES_EVOLVING_TELEPATH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};

// Kes, Evolving Telepath: At the beginning of your end step, put a time counter on Kes, then draw X cards, where X is the number of time counters on her. Then if she has nine or more time counters on her, sacrifice her.
pub fn card() -> CardDefinition {
    let time_counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("time")),
    };
    CardDefinition::creature(
        KES_EVOLVING_TELEPATH,
        "Kes, Evolving Telepath",
        "{4}{U}",
        &["Ocampa", "Advisor"],
        2,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("time"), 1),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: time_counters(),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: time_counters(),
                        n: 9,
                    },
                    Effect::sacrifice(Objects::This),
                ),
            ]),
        )
        .with_text("At the beginning of your end step, put a time counter on Kes, then draw X cards, where X is the number of time counters on her. Then if she has nine or more time counters on her, sacrifice her."),
    )
}
