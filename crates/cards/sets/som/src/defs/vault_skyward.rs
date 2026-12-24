use crate::ids::VAULT_SKYWARD;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vault Skyward: Target creature gains flying until end of turn. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VAULT_SKYWARD, "Vault Skyward", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::Untap(Objects::Target(0)),
        ]),
    )
}
