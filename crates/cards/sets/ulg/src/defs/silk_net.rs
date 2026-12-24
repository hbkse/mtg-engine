use crate::ids::SILK_NET;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Silk Net: Target creature gets +1/+1 and gains reach until end of turn. (It can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SILK_NET, "Silk Net", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(Objects::Target(0), 1, 1),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
        ]),
    )
}
