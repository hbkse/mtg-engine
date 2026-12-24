use crate::helpers::*;
use crate::ids::MALEVOLENT_CHANDELIER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Malevolent Chandelier: Flying
// {2}: Put target card from a graveyard on the bottom of its owner's library. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MALEVOLENT_CHANDELIER,
        "Malevolent Chandelier",
        "{6}",
        &["Construct"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().for_any_player())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{2}: Put target card from a graveyard on the bottom of its owner's library. Activate only as a sorcery."),
    )
}
