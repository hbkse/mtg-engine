use crate::ids::FINAL_STING_FAERIE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Final-Sting Faerie: Flying
// When this creature enters, destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FINAL_STING_FAERIE,
        "Final-Sting Faerie",
        "{3}{B}",
        &["Faerie", "Assassin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text(
            "When this creature enters, destroy target creature that was dealt damage this turn.",
        ),
    )
}
