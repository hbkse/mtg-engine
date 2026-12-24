use crate::helpers::opponents_creature;
use crate::ids::MANTICORE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Manticore: Flash
// Flying
// Tail Spikes — When this creature enters, destroy target creature an opponent controls that was dealt damage this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MANTICORE, "Manticore", "{3}{B}", &["Manticore"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    opponents_creature()
                        .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Tail Spikes — When this creature enters, destroy target creature an opponent controls that was dealt damage this turn."),
        )
}
