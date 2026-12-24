use crate::ids::PROGENITUS;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Progenitus: Protection from everything. If Progenitus would be put into a graveyard from anywhere, reveal Progenitus and shuffle it into its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROGENITUS,
        "Progenitus",
        "{W}{W}{U}{U}{B}{B}{R}{R}{G}{G}",
        &["Hydra", "Avatar"],
        10,
        10,
    )
    .legendary()
    .with_ability(Ability::ProtectionFrom(ObjectFilter::in_zone(
        FilterZone::Any,
    )))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any).this(),
        },
        instead: Instead::ShuffleIntoLibrary,
    }))
}
