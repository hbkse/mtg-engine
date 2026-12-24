use crate::ids::CONTAINMENT_PRIEST;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Containment Priest: Flash
// If a nontoken creature would enter and it wasn't cast, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONTAINMENT_PRIEST,
        "Containment Priest",
        "{1}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Enters {
            what: ObjectFilter::creature().token(false).not_cast(),
        },
        instead: Instead::Exile,
    }))
}
