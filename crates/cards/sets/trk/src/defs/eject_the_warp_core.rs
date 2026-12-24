use crate::helpers::*;
use crate::ids::EJECT_THE_WARP_CORE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Eject the Warp Core: Kicker—Sacrifice an artifact or creature. (You may sacrifice an artifact or creature in addition to any other costs as you cast this spell.)
// Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets -6/-6 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EJECT_THE_WARP_CORE, "Eject the Warp Core", "{1}{B}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            artifact_or_creature().you_control(),
        )]))
        .spell(
            vec![TargetSpec::creature()],
            Effect::if_else(
                Condition::Kicked,
                Effect::pump(0, -6, -6),
                Effect::pump(0, -2, -2),
            ),
        )
}
