use crate::helpers::*;
use crate::ids::GAMEKEEPER;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Gamekeeper: When this creature dies, you may exile it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and put all other cards revealed this way into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GAMEKEEPER, "Gamekeeper", "{3}{G}", &["Elf"], 2, 2)
.with_ability(may_exile_as_it_dies(Effect::RevealUntil { player: PlayerRef::Controller, filter: ObjectFilter::card_in_library().with_type(CardType::Creature), destination: CardDestination::Battlefield, rest: RestDestination::Graveyard, count: None, choose: None }, "When this creature dies, you may exile it. If you do, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and put all other cards revealed this way into your graveyard."))
}
