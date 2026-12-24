use crate::helpers::*;
use crate::ids::BIG_PLAY;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Big Play: Target creature gets +2/+2 and gains reach until end of turn. Put a +1/+1 counter on it. (A creature with reach can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BIG_PLAY, "Big Play", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 2),
            Effect::gain_keyword(Objects::Target(0), Reach),
            plus_one_counter(Objects::Target(0)),
        ]),
    )
}
