use crate::ids::SILKENFIST_FIGHTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Silkenfist Fighter: Whenever this creature becomes blocked, untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILKENFIST_FIGHTER,
        "Silkenfist Fighter",
        "{1}{W}",
        &["Kor", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever this creature becomes blocked, untap it."),
    )
}
