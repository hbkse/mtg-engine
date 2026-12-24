use crate::ids::DRYAD_MILITANT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Dryad Militant: If an instant or sorcery card would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRYAD_MILITANT,
        "Dryad Militant",
        "{G/W}",
        &["Dryad", "Soldier"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::PutIntoGraveyard {
            what: ObjectFilter::in_zone(FilterZone::Any).any_type(&[Instant, Sorcery]),
        },
        instead: Instead::Exile,
    }))
}
