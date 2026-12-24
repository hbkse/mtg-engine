use crate::helpers::*;
use crate::ids::TASK_MAGE_ASSEMBLY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Activator, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Task Mage Assembly: When there are no creatures on the battlefield, sacrifice this enchantment.
// {2}: This enchantment deals 1 damage to target creature. Any player may activate this ability but only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TASK_MAGE_ASSEMBLY, "Task Mage Assembly", "{2}{R}")
        // Rule 603.8: a state trigger.
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(one_exists(ObjectFilter::creature())))),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("When there are no creatures on the battlefield, sacrifice this enchantment."),
        )
        .with_ability(
            // Rules 602.1b, 602.5d: any player, at sorcery speed.
            Ability::Activated(ActivatedAbility {
                activator: Activator::AnyPlayer,
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{2}")],
                    vec![TargetSpec::creature()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Fixed(1),
                    },
                )
            })
            .with_text("{2}: This enchantment deals 1 damage to target creature. Any player may activate this ability but only as a sorcery."),
        )
}
