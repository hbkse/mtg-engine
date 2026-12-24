use crate::helpers::*;
use crate::ids::MERCIFUL_MANDATE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Merciful Mandate: Untap all creatures you control. If it's a combat phase, you may end the combat phase. (Remove all attackers and blockers from combat. Exile all spells and abilities from the stack, including this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MERCIFUL_MANDATE, "Merciful Mandate", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(creatures_you_control())),
            // Rule 725.2: any step of it.
            Effect::when(
                Condition::DuringCombat {
                    before_blockers: false,
                },
                Effect::Optional {
                    effect: Box::new(Effect::EndTheCombatPhase),
                },
            ),
        ]),
    )
}
