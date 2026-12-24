use crate::helpers::*;
use crate::ids::FLYING_CRANE_TECHNIQUE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Flying Crane Technique: Untap all creatures you control. They gain flying and double strike until end of turn.
pub fn card() -> CardDefinition {
    let mine = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(
        FLYING_CRANE_TECHNIQUE,
        "Flying Crane Technique",
        "{3}{U}{R}{W}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(mine()),
            Effect::gain_keyword(mine(), Keyword::Flying),
            Effect::gain_keyword(mine(), Keyword::DoubleStrike),
        ]),
    )
}
