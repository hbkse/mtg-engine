use crate::ids::MACHINESMITH_AUTOMATON;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Machinesmith Automaton: Trample
// Whenever another artifact you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MACHINESMITH_AUTOMATON,
        "Machinesmith Automaton",
        "{2}{R}",
        &["Robot", "Villain"],
        2,
        2,
    )
    .also_type(Artifact)
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever another artifact you control enters, put a +1/+1 counter on this creature.",
        ),
    )
}
