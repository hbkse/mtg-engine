use crate::ids::ORNERY_GOBLIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Ornery Goblin: Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORNERY_GOBLIN,
        "Ornery Goblin",
        "{1}{R}",
        &["Goblin", "Warrior"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            // Rules 509.3a, 509.3d: once for each creature.
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
            ]),
            vec![],
            Effect::damage(1, That::Triggering),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature."),
    )
}
