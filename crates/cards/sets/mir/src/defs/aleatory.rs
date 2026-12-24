use crate::helpers::*;
use crate::ids::ALEATORY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Aleatory: Cast this spell only during combat after blockers are declared.
// Flip a coin. If you win the flip, target creature gets +1/+1 until end of turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALEATORY, "Aleatory", "{1}{R}")
        .with_ability(Ability::CastOnly(Condition::DuringCombatAfterBlockers))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::flip_coin(Some(Effect::pump(0, 1, 1)), None),
                draw_next_upkeep(),
            ]),
        )
}
