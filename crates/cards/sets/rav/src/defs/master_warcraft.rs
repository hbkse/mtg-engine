use crate::ids::MASTER_WARCRAFT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Master Warcraft: Cast this spell only before attackers are declared.
// You choose which creatures attack this turn.
// You choose which creatures block this turn and how those creatures block.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MASTER_WARCRAFT, "Master Warcraft", "{2}{R/W}{R/W}")
        // Rule 601.3.
        .with_ability(Ability::CastOnly(Condition::BeforeAttackersDeclared))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::this_turn_only(StaticAbility::ChoosesOpponentsAttackers),
                Effect::this_turn_only(StaticAbility::ChoosesOpponentsBlocks),
            ]),
        )
}
