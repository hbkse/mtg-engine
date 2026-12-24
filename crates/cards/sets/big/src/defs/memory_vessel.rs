use crate::ids::MEMORY_VESSEL;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Memory Vessel: {T}, Exile this artifact: Each player exiles the top seven cards of their library. Until your next turn, players may play cards they exiled this way, and they can't play cards from their hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MEMORY_VESSEL, "Memory Vessel", "{3}{R}{R}").with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap, Cost::ExileThis],
            vec![],
            Effect::seq(vec![
                // Each player may play only the cards they exiled.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::exile(Objects::TopOfLibrary {
                            of: PlayerRef::ThatPlayer,
                            count: Box::new(Amount::Fixed(7)),
                        })
                        .named("exiled"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            until: PlayUntil::YourNextTurn,
                            free: false,
                            cast_only: false,
                            terms: PlayTerms {
                                player: Some(PlayerRef::ThatPlayer),
                                ..Default::default()
                            },
                        },
                    ])),
                },
                Effect::UntilYourNextTurn(Box::new(Effect::player_gets(
                    PlayerRef::EachPlayer,
                    StaticAbility::CantPlayFromHand,
                ))),
            ]),
        )
        .with_text("{T}, Exile this artifact: Each player exiles the top seven cards of their library. Until your next turn, players may play cards they exiled this way, and they can't play cards from their hand. Activate only as a sorcery."),
    )
}
