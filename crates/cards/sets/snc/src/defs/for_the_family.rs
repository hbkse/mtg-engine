use crate::helpers::*;
use crate::ids::FOR_THE_FAMILY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// For the Family: Target creature gets +2/+2 until end of turn. If you control four or more creatures, that creature gets +4/+4 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOR_THE_FAMILY, "For the Family", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::if_else(
            control_at_least(creatures_you_control(), 4),
            Effect::pump(0, 4, 4),
            Effect::pump(0, 2, 2),
        ),
    )
}
