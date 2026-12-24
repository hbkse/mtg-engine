use crate::ids::SKEWER_SLINGER;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, That};
use mtg_engine_core::target::ObjectFilter;

// Skewer Slinger: Reach
// Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKEWER_SLINGER,
        "Skewer Slinger",
        "{1}{R}",
        &["Dwarf", "Knight"],
        1,
        3,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            // Rules 509.3a, 509.3d.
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
