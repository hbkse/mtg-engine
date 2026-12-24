use crate::ids::SPARE_DAGGER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spare Dagger: Equipped creature gets +1/+0 and has "Whenever this creature attacks, you may sacrifice Spare Dagger. When you do, this creature deals 1 damage to any target."
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SPARE_DAGGER, "Spare Dagger", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::permanent().granting_source(),
                        },
                        then: Some(Box::new(Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::any_target()],
                            effect: Box::new(Effect::DealDamage {
                                from: Objects::This,
                                to: DamageTo::Target(0),
                                amount: Amount::Fixed(1),
                            }),
                        })),
                        otherwise: None,
                    },
                )
                .with_text("Whenever this creature attacks, you may sacrifice Spare Dagger. When you do, this creature deals 1 damage to any target."),
            ),
        }))
}
