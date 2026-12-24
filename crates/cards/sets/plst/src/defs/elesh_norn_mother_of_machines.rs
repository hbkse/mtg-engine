use crate::ids::ELESH_NORN_MOTHER_OF_MACHINES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Elesh Norn, Mother of Machines: Vigilance
// If a permanent entering causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// Permanents entering don't cause abilities of permanents your opponents control to trigger.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELESH_NORN_MOTHER_OF_MACHINES,
        "Elesh Norn, Mother of Machines",
        "{4}{W}",
        &["Phyrexian", "Praetor"],
        4,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().you_control(),
        cause: Some(EventFilter::enters(ObjectFilter::permanent())),
    }))
    .with_ability(Ability::Static(
        StaticAbility::entering_doesnt_trigger(ObjectFilter::permanent())
            .of_sources(ObjectFilter::permanent().opponent_controls()),
    ))
}
