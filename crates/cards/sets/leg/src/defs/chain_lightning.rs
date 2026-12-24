use crate::helpers::*;
use crate::ids::CHAIN_LIGHTNING;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chain Lightning: Chain Lightning deals 3 damage to any target. Then that player or that permanent's controller may pay {R}{R}. If the player does, they may copy this spell and may choose a new target for that copy.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CHAIN_LIGHTNING, "Chain Lightning", "{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(3, 0),
            Effect::may_pay_to_copy_this_spell(
                PlayerRef::TargetOrItsController(0),
                ResolutionCost::Mana {
                    mana: cost("{R}{R}"),
                    life: 0,
                },
            ),
        ]),
    )
}
