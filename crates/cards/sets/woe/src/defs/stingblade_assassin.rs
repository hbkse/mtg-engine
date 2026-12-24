use crate::ids::STINGBLADE_ASSASSIN;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flash, Flying},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter, TargetSpec};

// Stingblade Assassin: Flash
// Flying
// When this creature enters, destroy target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STINGBLADE_ASSASSIN,
        "Stingblade Assassin",
        "{3}{B}",
        &["Faerie", "Assassin"],
        3,
        1,
    )
    .with_keywords(&[Flash, Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .opponent_controls()
                    // Rule 120.3: the creature is the one dealt the damage.
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature an opponent controls that was dealt damage this turn."),
    )
}
