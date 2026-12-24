use crate::helpers::*;
use crate::ids::CHONG_AND_LILY_NOMADS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chong and Lily, Nomads: Whenever one or more Bards you control attack, choose one —
// • Put a lore counter on each of any number of target Sagas you control.
// • Creatures you control get +1/+0 until end of turn for each lore counter among Sagas you control.
pub fn card() -> CardDefinition {
    let sagas = || ObjectFilter::permanent().subtype("Saga").you_control();
    CardDefinition::creature(
        CHONG_AND_LILY_NOMADS,
        "Chong and Lily, Nomads",
        "{3}{R}",
        &["Human", "Bard", "Ally"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Bard"), 1),
            None,
            vec![
                (
                    vec![TargetSpec::object(sagas()).any_number()],
                    put_counters(Objects::EachTarget, CounterKind::lore(), 1),
                ),
                (
                    vec![],
                    pump_all(
                        creatures_you_control(),
                        Amount::Aggregate {
                            over: Objects::Matching(sagas()),
                            what: Aggregate::TotalCounters(CounterKind::lore()),
                        },
                    ),
                ),
            ],
            false,
        )
        .with_text("Whenever one or more Bards you control attack, choose one —\n• Put a lore counter on each of any number of target Sagas you control.\n• Creatures you control get +1/+0 until end of turn for each lore counter among Sagas you control."),
    )
}
