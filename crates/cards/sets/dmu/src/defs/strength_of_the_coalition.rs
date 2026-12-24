use crate::helpers::*;
use crate::ids::STRENGTH_OF_THE_COALITION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Strength of the Coalition: Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
// Target creature you control gets +2/+2 until end of turn. If this spell was kicked, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        STRENGTH_OF_THE_COALITION,
        "Strength of the Coalition",
        "{G}",
    )
    .with_ability(Ability::kicker("{2}{W}"))
    .spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::when(
                Condition::Kicked,
                put_counters(
                    Objects::Matching(creatures_you_control()),
                    CounterKind::PlusOnePlusOne,
                    1,
                ),
            ),
        ]),
    )
}
