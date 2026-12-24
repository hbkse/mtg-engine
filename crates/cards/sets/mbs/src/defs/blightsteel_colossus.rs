use crate::ids::BLIGHTSTEEL_COLOSSUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::ability::{ProposedEvent, StaticAbility};
use mtg_engine_core::card::*;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Blightsteel Colossus: Trample, infect, indestructible
// If Blightsteel Colossus would be put into a graveyard from anywhere, reveal Blightsteel Colossus and shuffle it into its owner's library instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTSTEEL_COLOSSUS,
        "Blightsteel Colossus",
        "{12}",
        &["Phyrexian", "Golem"],
        11,
        11,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample, Keyword::Infect, Keyword::Indestructible])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any).this(),
        },
        instead: Instead::ShuffleIntoLibrary,
    }))
}
