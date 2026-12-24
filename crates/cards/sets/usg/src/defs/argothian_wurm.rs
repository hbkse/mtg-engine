use crate::helpers::*;
use crate::ids::ARGOTHIAN_WURM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Argothian Wurm: Trample
// When this creature enters, any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARGOTHIAN_WURM, "Argothian Wurm", "{3}{G}", &["Wurm"], 6, 6)
.with_keywords(&[Keyword::Trample])
// Rule 101.4: from the active player on, each may sacrifice a land.
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], Effect::ForEachPlayer { players: PlayerRef::EachPlayer, effect: Box::new(Effect::PayOrElse { payer: PlayerRef::ThatPlayer, cost: ResolutionCost::Sacrifice { filter: ObjectFilter::permanent().with_type(CardType::Land).controlled_by_that_player() }, then: Some(Box::new(Effect::PutIntoLibrary { what: Objects::This, position: LibraryPosition::Top })), otherwise: None }) }).with_text("When this creature enters, any player may sacrifice a land of their choice. If a player does, put this creature on top of its owner's library."))
}
