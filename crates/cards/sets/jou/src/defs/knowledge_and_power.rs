use crate::helpers::*;
use crate::ids::KNOWLEDGE_AND_POWER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Knowledge and Power: Whenever you scry, you may pay {2}. If you do, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KNOWLEDGE_AND_POWER, "Knowledge and Power", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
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
        .with_text("Whenever you scry, you may pay {2}. If you do, this enchantment deals 2 damage to any target."),
    )
}
