use crate::helpers::*;
use crate::ids::DRAG_THE_CANAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Drag the Canal: Create a 2/2 white and blue Detective creature token. If a creature died this turn, you gain 2 life, surveil 2, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(DRAG_THE_CANAL, "Drag the Canal", "{U}{B}").spell(
        vec![],
        Effect::seq(vec![
            create_detective(1),
            Effect::when(
                Condition::creature_died_this_turn(),
                Effect::seq(vec![
                    Effect::gain_life(2),
                    Effect::surveil(2),
                    Effect::investigate(),
                ]),
            ),
        ]),
    )
}
