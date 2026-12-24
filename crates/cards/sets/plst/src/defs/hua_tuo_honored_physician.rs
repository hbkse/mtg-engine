use crate::helpers::*;
use crate::ids::HUA_TUO_HONORED_PHYSICIAN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Hua Tuo, Honored Physician: {T}: Put target creature card from your graveyard on top of your library. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUA_TUO_HONORED_PHYSICIAN, "Hua Tuo, Honored Physician", "{1}{G}{G}", &["Human"], 1, 2).legendary().with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(creature_card_in_your_graveyard())], Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::Top })).with_text("{T}: Put target creature card from your graveyard on top of your library. Activate only during your turn, before attackers are declared."))
}
