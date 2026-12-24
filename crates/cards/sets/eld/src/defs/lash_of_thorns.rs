use crate::ids::LASH_OF_THORNS;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lash of Thorns: Target creature gets +2/+1 and gains deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LASH_OF_THORNS, "Lash of Thorns", "{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, 2, 1),
            Effect::gain_keyword(Objects::Target(0), Deathtouch),
        ]),
    )
}
