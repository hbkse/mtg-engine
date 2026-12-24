use crate::helpers::*;
use crate::ids::ERESTOR_OF_THE_COUNCIL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Erestor of the Council: Whenever players finish voting, each opponent who voted for a choice you voted for creates a Treasure token. You scry X, where X is the number of opponents who voted for a choice you didn't vote for. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERESTOR_OF_THE_COUNCIL, "Erestor of the Council", "{1}{G}{U}", &["Elf", "Noble"], 2, 4).legendary()
.with_ability(Ability::triggered(Trigger::players_finish_voting(), vec![], Effect::seq(vec![
    Effect::ForEachPlayer { players: PlayerRef::OpponentsVoting { for_yours: true }, effect: Box::new(Effect::create_tokens_for(PlayerRef::ThatPlayer, token("ltc", token_ids::TREASURE), Amount::Fixed(1))) },
    Effect::Scry(Amount::CountPlayers { players: PlayerRef::OpponentsVoting { for_yours: false }, condition: Box::new(Condition::All(vec![])) }),
    Effect::draw(1),
])).with_text("Whenever players finish voting, each opponent who voted for a choice you voted for creates a Treasure token. You scry X, where X is the number of opponents who voted for a choice you didn't vote for. Draw a card."))
}
