use crate::helpers::*;
use crate::ids::THRAN_FOUNDRY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thran Foundry: {1}, {T}, Exile this artifact: Target player shuffles their graveyard into their library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THRAN_FOUNDRY, "Thran Foundry", "{1}")
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap, Cost::ExileThis], vec![TargetSpec::player()], Effect::PutIntoLibrary { what: Objects::Matching(ObjectFilter::card_in_graveyard().controlled_by_target(0)), position: LibraryPosition::Shuffled }).with_text("{1}, {T}, Exile this artifact: Target player shuffles their graveyard into their library."))
}
