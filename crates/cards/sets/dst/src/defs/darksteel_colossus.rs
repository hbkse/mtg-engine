use crate::ids::DARKSTEEL_COLOSSUS;
use mtg_engine_core::ability::{Ability, Instead, Keyword::*, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Darksteel Colossus: Trample, indestructible. If Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus and shuffle it into its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSTEEL_COLOSSUS,
        "Darksteel Colossus",
        "{11}",
        &["Golem"],
        11,
        11,
    )
    .also_type(Artifact)
    .with_keywords(&[Trample, Indestructible])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any).this(),
        },
        instead: Instead::ShuffleIntoLibrary,
    }))
}
