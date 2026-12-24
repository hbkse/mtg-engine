use crate::ids::DESPERATE_LUNGE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Desperate Lunge: Target creature gets +2/+2 and gains flying until end of turn. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPERATE_LUNGE, "Desperate Lunge", "{1}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::gain_life(2),
        ]),
    )
}
