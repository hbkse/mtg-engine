use crate::helpers::{opponents_creatures, pump_all};
use crate::ids::ELIMINATE_THE_IMPOSSIBLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Eliminate the Impossible: Investigate. Creatures your opponents control get -2/-0 until end of turn. If any of them are suspected, they're no longer suspected. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        ELIMINATE_THE_IMPOSSIBLE,
        "Eliminate the Impossible",
        "{1}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::investigate(),
            pump_all(opponents_creatures(), Amount::Fixed(-2)),
            Effect::Suspect {
                what: Objects::Matching(opponents_creatures().suspected(true)),
                suspected: false,
            },
        ]),
    )
}
