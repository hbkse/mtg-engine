use crate::helpers::*;
use crate::ids::EPITAPH_GOLEM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Epitaph Golem: {2}: Put target card from your graveyard on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EPITAPH_GOLEM, "Epitaph Golem", "{5}", &["Golem"], 3, 5)
        .also_type(Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().you_control(),
                )],
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
            )
            .with_text("{2}: Put target card from your graveyard on the bottom of your library."),
        )
}
