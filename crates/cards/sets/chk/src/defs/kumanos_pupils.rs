use crate::ids::KUMANOS_PUPILS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kumano's Pupils: If a creature dealt damage by this creature this turn would die, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUMANOS_PUPILS,
        "Kumano's Pupils",
        "{4}{R}",
        &["Human", "Shaman"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::creature().damaged_by_source(),
        },
        instead: Instead::Exile,
    }))
}
