use crate::helpers::*;
use crate::ids::THORNMANTLE_STRIKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thornmantle Striker: When this creature enters, choose one —
// • Remove X counters from target permanent, where X is the number of Elves you control.
// • Target creature an opponent controls gets -X/-X until end of turn, where X is the number of Elves you control.
pub fn card() -> CardDefinition {
    let elves = || count(ObjectFilter::permanent().subtype("Elf").you_control());
    CardDefinition::creature(
        THORNMANTLE_STRIKER,
        "Thornmantle Striker",
        "{4}{B}",
        &["Elf", "Rogue"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(ObjectFilter::permanent())],
                    Effect::RemoveCountersOfAnyKind {
                        from: Objects::Target(0),
                        count: elves(),
                    },
                ),
                (
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::Scaled(Box::new(elves()), -1),
                        toughness: Amount::Scaled(Box::new(elves()), -1),
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
