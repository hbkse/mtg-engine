use crate::helpers::*;
use crate::ids::MOGG_CANNON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mogg Cannon: {T}: Target creature you control gets +1/+0 and gains flying until end of turn. Destroy that creature at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOGG_CANNON, "Mogg Cannon", "{2}").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                pump_and_grant(Objects::Target(0), 1, 0, Keyword::Flying),
                at_next_end_step(Effect::Destroy(Objects::Target(0))),
            ]),
        )
        .with_text("{T}: Target creature you control gets +1/+0 and gains flying until end of turn. Destroy that creature at the beginning of the next end step."),
    )
}
