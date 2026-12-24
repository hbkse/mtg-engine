use crate::ids::LURKING_DEADEYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Lurking Deadeye: Flash
// When this creature enters, destroy target creature that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LURKING_DEADEYE,
        "Lurking Deadeye",
        "{3}{B}",
        &["Human", "Assassin"],
        4,
        2,
    )
    .with_keywords(&[Keyword::Flash])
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
