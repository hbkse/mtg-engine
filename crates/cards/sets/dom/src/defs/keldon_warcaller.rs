use crate::ids::KELDON_WARCALLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Keldon Warcaller: Whenever this creature attacks, put a lore counter on target Saga you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_WARCALLER,
        "Keldon Warcaller",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Saga").you_control(),
            )],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::lore(),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever this creature attacks, put a lore counter on target Saga you control.",
        ),
    )
}
