use crate::helpers::*;
use crate::ids::LIGHTNING_CLOUD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lightning Cloud: Whenever a player casts a red spell, you may pay {R}. If you do, this enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIGHTNING_CLOUD, "Lightning Cloud", "{3}{R}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Any, ObjectFilter::spell().color(Color::Red)),
            vec![TargetSpec::any_target()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::damage(1, 0))),
                otherwise: None,
            },
        )
        .with_text("Whenever a player casts a red spell, you may pay {R}. If you do, this enchantment deals 1 damage to any target."),
    )
}
