use crate::helpers::*;
use crate::ids::OVERPOWERING_ATTACK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Overpowering Attack: Freerunning {2}{R} (You may cast this spell for its freerunning cost if you dealt combat damage to a player this turn with an Assassin or commander.)
// Untap all creatures you control that attacked this turn. If it's your main phase, there is an additional combat phase after this phase, followed by an additional main phase.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(OVERPOWERING_ATTACK, "Overpowering Attack", "{3}{R}{R}")
        .with_ability(Ability::freerunning("{2}{R}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Untap(Objects::Matching(
                    creatures_you_control().attacked_this_turn(),
                )),
                Effect::when(
                    Condition::All(vec![
                        Condition::YourTurn,
                        Condition::Any(vec![
                            Condition::DuringStep(Step::PrecombatMain),
                            Condition::DuringStep(Step::PostcombatMain),
                        ]),
                    ]),
                    // Rule 500.8.
                    Effect::additional_combat_and_main_phase(),
                ),
            ]),
        )
}
