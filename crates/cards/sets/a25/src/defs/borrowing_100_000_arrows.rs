use crate::helpers::*;
use crate::ids::BORROWING_100_000_ARROWS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Borrowing 100,000 Arrows: Draw a card for each tapped creature target opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BORROWING_100_000_ARROWS,
        "Borrowing 100,000 Arrows",
        "{2}{U}",
    )
    .spell(
        vec![TargetSpec::opponent()],
        Effect::DrawCards {
            player: PlayerRef::Controller,
            count: count(
                ObjectFilter::creature()
                    .tapped(true)
                    .controlled_by_target(0),
            ),
        },
    )
}
