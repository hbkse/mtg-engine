use crate::helpers::*;
use crate::ids::SAVAGE_BEATING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Savage Beating: Cast this spell only during combat on your turn.
// Choose one —
// • Creatures you control gain double strike until end of turn.
// • Untap all creatures you control. After this phase, there is an additional combat phase.
// Entwine {1}{R}
pub fn card() -> CardDefinition {
    CardDefinition::instant(SAVAGE_BEATING, "Savage Beating", "{3}{R}{R}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::YourTurn,
            Condition::DuringCombat {
                before_blockers: false,
            },
        ])))
        .modal(vec![
            (
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::DoubleStrike,
                ),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::Untap(Objects::Matching(creatures_you_control())),
                    Effect::additional_combat_phase(),
                ]),
            ),
        ])
        .with_ability(Ability::entwine("{1}{R}"))
}
