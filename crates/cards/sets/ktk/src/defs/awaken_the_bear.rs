use crate::ids::AWAKEN_THE_BEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Awaken the Bear: Target creature gets +3/+3 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AWAKEN_THE_BEAR, "Awaken the Bear", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 3, 3),
            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
        ]),
    )
}
