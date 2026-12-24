use crate::ids::OPEN_THE_WAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Open the Way: X can't be greater than the number of players in the game.
// Reveal cards from the top of your library until you reveal X land cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let players_in_game = Amount::CountPlayers {
        players: PlayerRef::EachPlayer,
        condition: Box::new(Condition::All(vec![])),
    };
    CardDefinition::sorcery(OPEN_THE_WAY, "Open the Way", "{X}{G}{G}")
        // Rule 601.2b: judged with the X announced.
        .with_ability(Ability::CastOnly(Condition::AmountAtLeast {
            amount: Amount::Minus(Box::new(players_in_game), Box::new(Amount::X)),
            n: 0,
        }))
        .spell(
            vec![],
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                count: Some(Amount::X),
                choose: None,
            },
        )
}
