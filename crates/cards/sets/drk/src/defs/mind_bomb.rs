use crate::ids::MIND_BOMB;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};

// Mind Bomb: Each player may discard up to three cards. Mind Bomb deals damage to each player equal to 3 minus the number of cards they discarded this way.
pub fn card() -> CardDefinition {
    let left = |who: Who| {
        Amount::Minus(
            Box::new(Amount::Fixed(3)),
            Box::new(Amount::CountEvents {
                event: EventFilter::new(EventKind::Discarded).by(who),
                window: Window::ThisResolution,
            }),
        )
    };
    CardDefinition::sorcery(MIND_BOMB, "Mind Bomb", "{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 701.9b: each player chooses from none to three.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::DiscardAnyNumber {
                    player: PlayerRef::ThatPlayer,
                    max: Some(Amount::Fixed(3)),
                }),
            },
            // Rules 608.2h / 120.4: every discard is done before any damage;
            // then one damage event, dealt to both at the same time, for each
            // player's own discards this way.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Players(PlayerRef::Controller), left(Who::You)),
                    (
                        DamageTo::Players(PlayerRef::EachOpponent),
                        left(Who::Opponent),
                    ),
                ],
            ),
        ]),
    )
}
