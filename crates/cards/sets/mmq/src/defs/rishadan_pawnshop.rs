use crate::helpers::*;
use crate::ids::RISHADAN_PAWNSHOP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rishadan Pawnshop: {2}, {T}: Shuffle target nontoken permanent you control into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RISHADAN_PAWNSHOP, "Rishadan Pawnshop", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().token(false).you_control(),
            )],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Shuffled,
            },
        )
        .with_text(
            "{2}, {T}: Shuffle target nontoken permanent you control into its owner's library.",
        ),
    )
}
