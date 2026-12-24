use crate::ids::MANDATE_OF_PEACE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mandate of Peace: Cast this spell only during combat.
// Your opponents can't cast spells this turn.
// End the combat phase. (Remove all attackers and blockers from combat. Exile all spells and abilities from the stack, including this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MANDATE_OF_PEACE, "Mandate of Peace", "{1}{W}")
        .with_ability(Ability::CastOnly(Condition::DuringCombat {
            before_blockers: false,
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 101.2: a "can't" for the rest of the turn.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::CantCast {
                    spells: ObjectFilter::spell(),
                    casters: Who::Opponent,
                })]),
                // Rule 725.2.
                Effect::EndTheCombatPhase,
            ]),
        )
}
