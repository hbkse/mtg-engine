use crate::helpers::*;
use crate::ids::CHIEF_OF_THE_FOUNDRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::Predicate;

// Chief of the Foundry: Other artifact creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHIEF_OF_THE_FOUNDRY,
        "Chief of the Foundry",
        "{3}",
        &["Construct"],
        2,
        3,
    )
    .also_type(Artifact)
    .with_ability(Ability::anthem(
        // `with_type` would widen the type list ("creature or artifact"):
        // artifact is a second predicate.
        creatures_you_control()
            .with(Predicate::Type(vec![Artifact]))
            .other(),
        1,
        1,
    ))
}
