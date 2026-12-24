use crate::helpers::*;
use crate::ids::AYULA_QUEEN_AMONG_BEARS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ayula, Queen Among Bears: Whenever another Bear you control enters, choose one —
// • Put two +1/+1 counters on target Bear.
// • Target Bear you control fights target creature you don't control.
pub fn card() -> CardDefinition {
    let bear = || ObjectFilter::permanent().subtype("Bear");
    CardDefinition::creature(
        AYULA_QUEEN_AMONG_BEARS,
        "Ayula, Queen Among Bears",
        "{1}{G}",
        &["Bear"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::enters(bear().you_control().other()),
            None,
            vec![
                (
                    vec![TargetSpec::object(bear())],
                    put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
                ),
                (
                    vec![
                        TargetSpec::object(bear().you_control()),
                        TargetSpec::object(opponents_creature()),
                    ],
                    // Rule 701.14b: nothing happens unless both are creatures.
                    Effect::Fight {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    },
                ),
            ],
            false,
        )
        .with_text("Whenever another Bear you control enters, choose one —\n• Put two +1/+1 counters on target Bear.\n• Target Bear you control fights target creature you don't control."),
    )
}
