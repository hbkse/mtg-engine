use crate::helpers::*;
use crate::ids::LIGHTNING_RIFT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Lightning Rift: Whenever a player cycles a card, you may pay {1}. If you do, this enchantment deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHTNING_RIFT, "Lightning Rift", "{1}{R}").with_ability(
        Ability::triggered(
            Trigger::On(EventFilter::new(EventKind::Cycled)),
            vec![TargetSpec::any_target()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::damage(2, 0))),
                otherwise: None,
            },
        )
        .with_text("Whenever a player cycles a card, you may pay {1}. If you do, this enchantment deals 2 damage to any target."),
    )
}
