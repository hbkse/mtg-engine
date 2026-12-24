use crate::ids::HOARDING_RECLUSE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hoarding Recluse: Reach, deathtouch
// When this creature dies, put up to one other target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOARDING_RECLUSE,
        "Hoarding Recluse",
        "{3}{G}",
        &["Spider"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::dies(ObjectFilter::attached_self()),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().other()).optional()],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("When this creature dies, put up to one other target card from a graveyard on the bottom of its owner's library."),
    )
}
