use crate::helpers::*;
use crate::ids::SOLFATARA;
use mtg_engine_core::ability::{StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Solfatara: Target player can't play lands this turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLFATARA, "Solfatara", "{2}{R}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Target(0),
                StaticAbility::cant_play_lands(Who::You),
            ),
            draw_next_upkeep(),
        ]),
    )
}
