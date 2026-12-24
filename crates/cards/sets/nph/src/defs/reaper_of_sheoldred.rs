use crate::ids::REAPER_OF_SHEOLDRED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Reaper of Sheoldred: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Whenever a source deals damage to this creature, that source's controller gets a poison counter.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPER_OF_SHEOLDRED,
        "Reaper of Sheoldred",
        "{4}{B}",
        &["Phyrexian", "Horror"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        // Once for each source (rule 603.2c).
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt).object(ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::poison_counters(PlayerRef::ControllerOf(That::TriggeringOther), 1),
        )
        .with_text("Whenever a source deals damage to this creature, that source's controller gets a poison counter."),
    )
}
