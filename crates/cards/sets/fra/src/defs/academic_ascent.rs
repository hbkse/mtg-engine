use crate::ids::ACADEMIC_ASCENT;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Academic Ascent: Target creature gets +2/+2 and gains flying until end of turn.
// Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(ACADEMIC_ASCENT, "Academic Ascent", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Flying),
            Effect::empower_jace(2),
        ]),
    )
}
