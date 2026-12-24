use crate::helpers::*;
use crate::ids::SEARING_MEDITATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Searing Meditation: Whenever you gain life, you may pay {2}. If you do, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEARING_MEDITATION, "Searing Meditation", "{1}{R}{W}").with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![TargetSpec::any_target()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::damage(2, 0))),
                otherwise: None,
            },
        )
        .with_text("Whenever you gain life, you may pay {2}. If you do, this enchantment deals 2 damage to any target."),
    )
}
