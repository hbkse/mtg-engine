use crate::helpers::cost;
use crate::ids::EQUILIBRIUM;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Equilibrium: Whenever you cast a creature spell, you may pay {1}. If you do, return target creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EQUILIBRIUM, "Equilibrium", "{1}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().with_type(CardType::Creature),
            ),
            vec![TargetSpec::creature()],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a creature spell, you may pay {1}. If you do, return target creature to its owner's hand."),
    )
}
