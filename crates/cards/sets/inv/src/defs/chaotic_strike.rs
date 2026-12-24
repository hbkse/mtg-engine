use crate::ids::CHAOTIC_STRIKE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Chaotic Strike: Cast this spell only during combat after blockers are declared.
// Flip a coin. If you win the flip, target creature gets +1/+1 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAOTIC_STRIKE, "Chaotic Strike", "{1}{R}")
        .with_ability(Ability::CastOnly(Condition::DuringCombatAfterBlockers))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::flip_coin(Some(Effect::pump(0, 1, 1)), None),
                Effect::draw(1),
            ]),
        )
}
