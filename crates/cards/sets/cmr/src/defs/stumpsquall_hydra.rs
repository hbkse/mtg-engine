use crate::ids::STUMPSQUALL_HYDRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Stumpsquall Hydra: When this creature enters, distribute X +1/+1 counters among it and any number of commanders.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUMPSQUALL_HYDRA,
        "Stumpsquall Hydra",
        "{X}{G}{G}{G}",
        &["Hydra"],
        1,
        1,
    )
    .with_ability(
        // Rules 107.3m / 608.2d: X as it was cast, divided as it resolves.
        Ability::when_enters(Effect::DistributeCounters {
            among: ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().commander(),
            ]),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::X,
        })
        .with_text("When this creature enters, distribute X +1/+1 counters among it and any number of commanders."),
    )
}
