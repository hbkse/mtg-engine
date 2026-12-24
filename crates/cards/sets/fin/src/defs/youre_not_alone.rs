use crate::helpers::*;
use crate::ids::YOURE_NOT_ALONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// You're Not Alone: Target creature gets +2/+2 until end of turn. If you control three or more creatures, it gets +4/+4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(YOURE_NOT_ALONE, "You're Not Alone", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            control_at_least(creatures_you_control(), 3),
            Effect::pump(0, 4, 4),
            Effect::pump(0, 2, 2),
        ),
    )
}
