use crate::ids::LABYRINTH_CHAMPION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Labyrinth Champion: Heroic — Whenever you cast a spell that targets this creature, this creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LABYRINTH_CHAMPION, "Labyrinth Champion", "{3}{R}", &["Human", "Warrior"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("Heroic — Whenever you cast a spell that targets this creature, this creature deals 2 damage to any target."),
        )
}
