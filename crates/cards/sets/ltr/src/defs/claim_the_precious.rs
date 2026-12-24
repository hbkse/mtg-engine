use crate::ids::CLAIM_THE_PRECIOUS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Claim the Precious: Destroy target creature. The Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLAIM_THE_PRECIOUS, "Claim the Precious", "{1}{B}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::ring_tempts_you(),
        ]),
    )
}
