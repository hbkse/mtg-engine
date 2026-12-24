use crate::ids::GLORIOUS_END;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Glorious End: End the turn. (Exile all spells and abilities from the stack, including this card. The player whose turn it is discards down to their maximum hand size. Damage wears off, and "this turn" and "until end of turn" effects end.)
// At the beginning of your next end step, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLORIOUS_END, "Glorious End", "{2}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::step_begins(Step::End, Who::You))),
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            ),
            Effect::EndTheTurn,
        ]),
    )
}
