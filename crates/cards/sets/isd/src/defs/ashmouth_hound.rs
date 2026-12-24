use crate::ids::ASHMOUTH_HOUND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ashmouth Hound: Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASHMOUTH_HOUND, "Ashmouth Hound", "{1}{R}", &["Elemental", "Dog"], 2, 1)
        .with_ability(
            // Rule 603.7c.
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(ObjectFilter::creature()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(ObjectFilter::creature()),
                    },
                ]),
                vec![],
                Effect::damage(1, That::Triggering),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a creature, this creature deals 1 damage to that creature."),
        )
}
