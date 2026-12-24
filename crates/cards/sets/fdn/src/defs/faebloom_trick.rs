use crate::helpers::*;
use crate::ids::FAEBLOOM_TRICK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Faebloom Trick: Create two 1/1 blue Faerie creature tokens with flying. When you do, tap target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAEBLOOM_TRICK, "Faebloom Trick", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("fdn", token_ids::FAERIE_1_1_BLUE_FLYING), 2),
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::creature().opponent_controls()],
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        ]),
    )
}
