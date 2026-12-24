use crate::helpers::*;
use crate::ids::RUBBLEBELT_RAIDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Rubblebelt Raiders: Whenever this creature attacks, put a +1/+1 counter on it for each attacking creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUBBLEBELT_RAIDERS,
        "Rubblebelt Raiders",
        "{1}{R/G}{R/G}{R/G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: count(creatures_you_control().attacking()),
            },
        )
        .with_text("Whenever this creature attacks, put a +1/+1 counter on it for each attacking creature you control."),
    )
}
