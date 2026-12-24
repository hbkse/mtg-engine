use crate::ids::SOMBERWALD_VIGILANTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Somberwald Vigilante: Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOMBERWALD_VIGILANTE, "Somberwald Vigilante", "{R}", &["Human", "Warrior"], 1, 1)
        .with_ability(
            // Rule 603.7c.
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(ObjectFilter::creature()),
                },
                vec![],
                Effect::damage(1, That::Triggering),
            )
            .with_text("Whenever this creature becomes blocked by a creature, this creature deals 1 damage to that creature."),
        )
}
