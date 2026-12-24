use crate::ids::SHAPE_THE_SANDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shape the Sands: Target creature gets +0/+5 and gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHAPE_THE_SANDS, "Shape the Sands", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 0, 5),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        ]),
    )
}
