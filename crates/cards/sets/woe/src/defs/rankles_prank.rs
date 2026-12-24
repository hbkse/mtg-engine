use crate::ids::RANKLES_PRANK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rankle's Prank: Choose one or more —
// • Each player discards two cards.
// • Each player loses 4 life.
// • Each player sacrifices two creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RANKLES_PRANK, "Rankle's Prank", "{2}{B}{B}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![],
                    Effect::Discard {
                        player: PlayerRef::EachPlayer,
                        count: Some(Amount::Fixed(2)),
                    },
                ),
                (
                    vec![],
                    Effect::LoseLife {
                        player: PlayerRef::EachPlayer,
                        amount: Amount::Fixed(4),
                    },
                ),
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(2),
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
