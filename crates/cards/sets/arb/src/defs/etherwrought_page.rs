use crate::helpers::*;
use crate::ids::ETHERWROUGHT_PAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Etherwrought Page: At the beginning of your upkeep, choose one —
// • You gain 2 life.
// • Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// • Each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ETHERWROUGHT_PAGE, "Etherwrought Page", "{1}{W}{U}{B}").with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (vec![], Effect::gain_life(2)),
                (vec![], Effect::Surveil(Amount::Fixed(1))),
                (vec![], lose(1, PlayerRef::EachOpponent)),
            ],
            false,
        )
        .with_text("At the beginning of your upkeep, choose one —\n• You gain 2 life.\n• Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)\n• Each opponent loses 1 life."),
    )
}
