use crate::helpers::*;
use crate::ids::ORNERY_KUDU;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ornery Kudu: When this creature enters, put a -1/-1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORNERY_KUDU, "Ornery Kudu", "{2}{G}", &["Antelope"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 1),
            )
            .with_text(
                "When this creature enters, put a -1/-1 counter on target creature you control.",
            ),
        )
}
