use crate::helpers::*;
use crate::ids::WILL_OF_THE_JESKAI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Will of the Jeskai: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Each player may discard their hand and draw five cards.
// • Each instant and sorcery card in your graveyard gains flashback until end of turn. The flashback cost is equal to its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILL_OF_THE_JESKAI, "Will of the Jeskai", "{3}{R}")
        .modal(vec![
            (
                vec![],
                Effect::EachPlayerMay {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::EachWhoDoes,
                            count: None,
                        },
                        Effect::DrawCards {
                            player: PlayerRef::EachWhoDoes,
                            count: Amount::Fixed(5),
                        },
                    ])),
                },
            ),
            (
                vec![],
                Effect::GainFlashbackForManaCost {
                    what: Objects::Matching(instant_or_sorcery_in_your_graveyard()),
                },
            ),
        ])
        // Rules 700.2d / 601.2b, judged as the modes are chosen.
        .choosing_more_if(you_control_a_commander(), 1, 2)
}
