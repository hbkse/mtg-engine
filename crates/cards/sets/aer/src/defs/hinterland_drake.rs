use crate::ids::HINTERLAND_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Hinterland Drake: Flying
// This creature can't block artifact creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HINTERLAND_DRAKE,
        "Hinterland Drake",
        "{2}{U}",
        &["Drake"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlockCreatures(
            ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
        ),
    }))
}
