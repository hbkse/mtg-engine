use crate::ids::CRAG_SAURIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Crag Saurian: Whenever a source deals damage to this creature, that source's controller gains control of this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAG_SAURIAN,
        "Crag Saurian",
        "{R}{R}{R}",
        &["Lizard"],
        4,
        4,
    )
    .with_ability(
        // Once for each source (rule 603.2c).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::GainControl {
                what: Objects::Matching(ObjectFilter::attached_self()),
                player: PlayerRef::ControllerOf(That::TriggeringOther),
                until_end_of_turn: false,
            },
        )
        .with_text("Whenever a source deals damage to this creature, that source's controller gains control of this creature."),
    )
}
