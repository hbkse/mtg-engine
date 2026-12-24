use crate::helpers::*;
use crate::ids::TALES_OF_THE_ANCESTORS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tales of the Ancestors: Each player with fewer cards in hand than the player with the most cards in hand draws cards equal to the difference.
// Foretell {1}{U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    let hand = || count(ObjectFilter::card_in_hand().controlled_by_that_player());
    CardDefinition::sorcery(TALES_OF_THE_ANCESTORS, "Tales of the Ancestors", "{3}{U}")
        .with_ability(Ability::foretell("{1}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                // Rule 608.2h: determined once, before anyone draws.
                Effect::call_amount(
                    "most",
                    Amount::GreatestForPlayers {
                        players: PlayerRef::EachPlayer,
                        amount: Box::new(hand()),
                    },
                ),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Minus(Box::new(Amount::named("most")), Box::new(hand())),
                    }),
                },
            ]),
        )
}
