use crate::ids::WYLULI_WOLF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Wyluli Wolf: {T}: Target creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WYLULI_WOLF, "Wyluli Wolf", "{1}{G}", &["Wolf"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::creature()],
            Effect::pump(0, 1, 1),
        )
        .with_text("{T}: Target creature gets +1/+1 until end of turn."),
    )
}
