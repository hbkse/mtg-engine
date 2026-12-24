use crate::helpers::*;
use crate::ids::REITO_LANTERN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Reito Lantern: {3}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(REITO_LANTERN, "Reito Lantern", "{2}").with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{3}: Put target card from a graveyard on the bottom of its owner's library."),
    )
}
