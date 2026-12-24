use crate::helpers::*;
use crate::ids::THE_BLACK_BREATH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// The Black Breath: Creatures your opponents control get -1/-1 until end of turn. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THE_BLACK_BREATH, "The Black Breath", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::pump(Objects::Matching(opponents_creatures()), -1, -1),
            Effect::ring_tempts_you(),
        ]),
    )
}
