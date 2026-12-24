use crate::ids::TELEPORT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Teleport: Cast this spell only during the declare attackers step.
// Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TELEPORT, "Teleport", "{U}{U}{U}")
        .with_ability(Ability::CastOnly(Condition::DuringStep(
            Step::DeclareAttackers,
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
}
