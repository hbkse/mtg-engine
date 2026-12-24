use crate::helpers::*;
use crate::ids::MIND_RAVEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Mind Ravel: Target player discards a card.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIND_RAVEL, "Mind Ravel", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(1, PlayerRef::Target(0)),
            // Rule 603.7: a delayed triggered ability.
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
