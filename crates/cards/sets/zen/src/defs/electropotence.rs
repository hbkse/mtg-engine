use crate::helpers::*;
use crate::ids::ELECTROPOTENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::TargetSpec;

// Electropotence: Whenever a creature you control enters, you may pay {2}{R}. If you do, that creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELECTROPOTENCE, "Electropotence", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![TargetSpec::any_target()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever a creature you control enters, you may pay {2}{R}. If you do, that creature deals damage equal to its power to any target."),
    )
}
