use crate::ids::TUINVALE_TREEFOLK_OAKEN_BOON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Tuinvale Treefolk
// // Oaken Boon: Put two +1/+1 counters on target creature. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TUINVALE_TREEFOLK_OAKEN_BOON,
        "Tuinvale Treefolk",
        "{5}{G}",
        &["Treefolk", "Druid"],
        6,
        5,
    )
    .with_adventure(
        CardDefinition::sorcery(TUINVALE_TREEFOLK_OAKEN_BOON, "Oaken Boon", "{3}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::PutCounters {
                    on: Objects::Target(0),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                },
            ),
    )
}
