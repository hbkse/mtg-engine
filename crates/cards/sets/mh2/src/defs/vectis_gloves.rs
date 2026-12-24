use crate::helpers::*;
use crate::ids::VECTIS_GLOVES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Vectis Gloves: Equipped creature gets +2/+0 and has artifact landwalk. (It can't be blocked as long as defending player controls an artifact land.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VECTIS_GLOVES, "Vectis Gloves", "{2}")
        .with_subtypes(&["Equipment"])
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        // Rules 702.14a / 702.14c: a land that is also an artifact.
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::landwalk(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .with(Predicate::Type(vec![CardType::Artifact])),
            ),
        ))
        .with_ability(Ability::equip("{2}"))
}
