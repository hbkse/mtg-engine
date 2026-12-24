use crate::helpers::*;
use crate::ids::DESPERATE_FUTURESCRIBE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Desperate Futurescribe: Flying At the beginning of combat on your turn, another target creature you control gets +1/+1 until end of turn. If you've scried or surveilled this turn, put a +1/+1 counter on that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESPERATE_FUTURESCRIBE,
        "Desperate Futurescribe",
        "{2}{W}{U}",
        &["Kor", "Scout"],
        3,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control().other()],
            // "... instead": a self-replacement (rule 614.15).
            Effect::if_else(
                scried_or_surveilled(),
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
                Effect::pump(0, 1, 1),
            ),
        )
        .with_text("At the beginning of combat on your turn, another target creature you control gets +1/+1 until end of turn. If you've scried or surveilled this turn, put a +1/+1 counter on that creature instead."),
    )
}
