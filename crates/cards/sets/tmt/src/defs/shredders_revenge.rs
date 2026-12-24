use crate::helpers::*;
use crate::ids::SHREDDERS_REVENGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Shredder's Revenge: Choose one —
// • Target player discards two cards.
// • Target player draws two cards and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SHREDDERS_REVENGE, "Shredder's Revenge", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::player()],
            discard_for(2, PlayerRef::Target(0)),
        ),
        (
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(2),
                },
                lose(2, PlayerRef::Target(0)),
            ]),
        ),
    ])
}
