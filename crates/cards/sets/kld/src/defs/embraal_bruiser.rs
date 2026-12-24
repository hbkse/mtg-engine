use crate::helpers::*;
use crate::ids::EMBRAAL_BRUISER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Embraal Bruiser: This creature enters tapped.
// This creature has menace as long as you control an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBRAAL_BRUISER,
        "Embraal Bruiser",
        "{1}{B}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().with_type(CardType::Artifact), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Menace)),
        },
    ))
}
