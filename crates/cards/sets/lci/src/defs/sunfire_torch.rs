use crate::ids::SUNFIRE_TORCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunfire Torch: Equipped creature gets +1/+0 and has "Whenever this creature attacks, you may sacrifice Sunfire Torch. When you do, this creature deals 2 damage to any target."
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SUNFIRE_TORCH, "Sunfire Torch", "{R}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        // Rule 201.5a: "Sunfire Torch" is the Equipment that granted it.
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
                            effect: Box::new(Effect::damage(2, 0)),
                        })),
                        otherwise: None,
                    },
                )
                .with_text("Whenever this creature attacks, you may sacrifice Sunfire Torch. When you do, this creature deals 2 damage to any target."),
            ),
        }))
}
