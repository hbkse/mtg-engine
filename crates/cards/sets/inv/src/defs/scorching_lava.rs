use crate::helpers::*;
use crate::ids::SCORCHING_LAVA;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scorching Lava: Kicker {R}
// Scorching Lava deals 2 damage to any target. If this spell was kicked, that creature can't be regenerated this turn and if it would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCORCHING_LAVA, "Scorching Lava", "{1}{R}")
        .with_ability(Ability::kicker("{R}"))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                Effect::damage(2, 0),
                Effect::when(
                    Condition::All(vec![
                        Condition::Kicked,
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature(),
                        },
                    ]),
                    Effect::seq(vec![
                        Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
                        exile_instead_of_dying(0),
                    ]),
                ),
            ]),
        )
}
