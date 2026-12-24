use crate::helpers::*;
use crate::ids::KARLOV_OF_THE_GHOST_COUNCIL;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Karlov of the Ghost Council: Whenever you gain life, put two +1/+1 counters on Karlov.
// {W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARLOV_OF_THE_GHOST_COUNCIL,
        "Karlov of the Ghost Council",
        "{W}{B}",
        &["Spirit", "Advisor"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            plus_one(Objects::This, 2),
        )
        .with_text("Whenever you gain life, put two +1/+1 counters on Karlov."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}{B}"),
                Cost::RemoveCounters {
                    counter: CounterKind::PlusOnePlusOne,
                    count: 6,
                },
            ],
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{W}{B}, Remove six +1/+1 counters from Karlov: Exile target creature."),
    )
}
