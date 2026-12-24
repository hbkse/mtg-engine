use crate::helpers::*;
use crate::ids::ULTIMATE_NULLIFICATION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ultimate Nullification: As an additional cost to cast this spell, sacrifice a legendary creature.
// Exile all creatures and graveyards. Put Ultimate Nullification on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ULTIMATE_NULLIFICATION, "Ultimate Nullification", "{4}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control().supertype(Supertype::Legendary),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                // One instruction: they're all exiled at once.
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::creature(),
                        ObjectFilter::card_in_graveyard(),
                    ]),
                )),
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Bottom,
                },
            ]),
        )
}
