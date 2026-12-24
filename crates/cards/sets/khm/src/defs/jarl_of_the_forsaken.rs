use crate::helpers::*;
use crate::ids::JARL_OF_THE_FORSAKEN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Jarl of the Forsaken: Flash
// When this creature enters, destroy target creature or planeswalker an opponent controls that was dealt damage this turn.
// Foretell {1}{B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JARL_OF_THE_FORSAKEN,
        "Jarl of the Forsaken",
        "{3}{B}",
        &["Zombie", "Cleric"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                creature_or_planeswalker()
                    .opponent_controls()
                    .events_this_turn(EventFilter::new(EventKind::DamageDealt), EventRole::Object),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature or planeswalker an opponent controls that was dealt damage this turn."),
    )
    .with_ability(Ability::foretell("{1}{B}"))
}
