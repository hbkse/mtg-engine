use crate::helpers::*;
use crate::ids::CARBONIZE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Carbonize: Carbonize deals 3 damage to any target. If it's a creature, it can't be regenerated this turn, and if it would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CARBONIZE, "Carbonize", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeRegenerated),
                    exile_instead_of_dying(0),
                ]),
            ),
        ]),
    )
}
