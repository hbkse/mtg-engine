use crate::helpers::*;
use crate::ids::WRETCHED_CONFLUENCE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Wretched Confluence: Choose three. You may choose the same mode more than once.
// • Target player draws a card and loses 1 life.
// • Target creature gets -2/-2 until end of turn.
// • Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WRETCHED_CONFLUENCE, "Wretched Confluence", "{3}{B}{B}").modal_choose(
        3,
        true,
        vec![
            (
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(1),
                    },
                    lose(1, PlayerRef::Target(0)),
                ]),
            ),
            (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
            (
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            ),
        ],
    )
}
