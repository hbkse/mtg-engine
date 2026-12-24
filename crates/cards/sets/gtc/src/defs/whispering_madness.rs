use crate::ids::WHISPERING_MADNESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Whispering Madness: Each player discards their hand, then draws cards equal to the greatest number of cards a player discarded this way.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WHISPERING_MADNESS, "Whispering Madness", "{2}{U}{B}")
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::EachPlayer,
                    count: None,
                },
                // Rule 608.2h: every discard done before anyone draws.
                Effect::DrawCards {
                    player: PlayerRef::EachPlayer,
                    count: Amount::GreatestForPlayers {
                        players: PlayerRef::EachPlayer,
                        amount: Box::new(Amount::CountEvents {
                            event: EventFilter::new(EventKind::Discarded)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        }),
                    },
                },
            ]),
        )
        .cipher()
}
