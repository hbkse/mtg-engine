use crate::helpers::*;
use crate::ids::ARBOR_ARMAMENT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arbor Armament: Put a +1/+1 counter on target creature. That creature gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARBOR_ARMAMENT, "Arbor Armament", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        ]),
    )
}
