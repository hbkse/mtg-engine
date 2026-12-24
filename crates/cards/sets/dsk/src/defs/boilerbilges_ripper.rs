use crate::ids::BOILERBILGES_RIPPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Boilerbilges Ripper: When this creature enters, you may sacrifice another creature or enchantment. When you do, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BOILERBILGES_RIPPER,
        "Boilerbilges Ripper",
        "{4}{R}",
        &["Human", "Assassin"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Enchantment])
                    .you_control()
                    .other(),
            },
            // Rule 603.12: the reflexive trigger chooses its target when it goes on the stack.
            then: Some(Box::new(Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::any_target()],
                effect: Box::new(Effect::damage(2, 0)),
            })),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice another creature or enchantment. When you do, this creature deals 2 damage to any target."),
    )
}
