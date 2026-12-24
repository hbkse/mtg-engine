use crate::ids::VINES_OF_THE_RECLUSE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vines of the Recluse: Target creature gets +1/+2 and gains reach until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VINES_OF_THE_RECLUSE, "Vines of the Recluse", "{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 1, 2),
            Effect::gain_keyword(Objects::Target(0), Keyword::Reach),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
