use crate::helpers::*;
use crate::ids::ANNIHILATING_FIRE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Annihilating Fire: Annihilating Fire deals 3 damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ANNIHILATING_FIRE, "Annihilating Fire", "{1}{R}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature(),
                },
                exile_instead_of_dying(0),
            ),
        ]),
    )
}
