use crate::helpers::*;
use crate::ids::NANTUKO_TRACER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nantuko Tracer: When this creature enters, you may put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NANTUKO_TRACER, "Nantuko Tracer", "{1}{G}", &["Insect", "Druid"], 2, 1)
    .with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::object(ObjectFilter::card_in_graveyard())], may(Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::Bottom })).with_text("When this creature enters, you may put target card from a graveyard on the bottom of its owner's library."))
}
