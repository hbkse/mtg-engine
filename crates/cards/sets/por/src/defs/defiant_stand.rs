use crate::helpers::*;
use crate::ids::DEFIANT_STAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Defiant Stand: Cast this spell only during the declare attackers step and only if you've been attacked this step.
// Target creature gets +1/+3 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFIANT_STAND, "Defiant Stand", "{1}{W}")
        .with_ability(cast_only_if_attacked_this_step())
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 1, 3),
                Effect::Untap(Objects::Target(0)),
            ]),
        )
}
