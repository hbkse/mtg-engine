use crate::helpers::*;
use crate::ids::HECATOMB;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hecatomb: When this enchantment enters, sacrifice this enchantment unless you sacrifice four creatures.
// Tap an untapped Swamp you control: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HECATOMB, "Hecatomb", "{1}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                // Rule 118.12: "unless" a cost paid as the ability resolves.
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::SacrificeSeveral {
                        filter: creatures_you_control(),
                        count: 4,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("When this enchantment enters, sacrifice this enchantment unless you sacrifice four creatures."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::permanent().subtype("Swamp").you_control(), 1)],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("Tap an untapped Swamp you control: This enchantment deals 1 damage to any target."),
        )
}
