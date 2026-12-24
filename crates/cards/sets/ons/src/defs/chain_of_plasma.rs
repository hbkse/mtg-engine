use crate::helpers::*;
use crate::ids::CHAIN_OF_PLASMA;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain of Plasma: Chain of Plasma deals 3 damage to any target. Then that player or that permanent's controller may discard a card. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CHAIN_OF_PLASMA, "Chain of Plasma", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::TargetOrItsController(0),
                ResolutionCost::Discard { count: 1 },
            ),
        ]),
    )
}
