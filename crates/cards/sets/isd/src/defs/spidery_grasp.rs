use crate::ids::SPIDERY_GRASP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spidery Grasp: Untap target creature. It gets +2/+4 and gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPIDERY_GRASP, "Spidery Grasp", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::pump(0, 2, 4),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        ]),
    )
}
