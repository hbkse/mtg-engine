use crate::ids::ELITE_SKIRMISHER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elite Skirmisher: Heroic — Whenever you cast a spell that targets this creature, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELITE_SKIRMISHER,
        "Elite Skirmisher",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, you may tap target creature."),
    )
}
