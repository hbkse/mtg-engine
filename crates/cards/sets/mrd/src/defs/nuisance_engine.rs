use crate::helpers::*;
use crate::ids::NUISANCE_ENGINE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Nuisance Engine: {2}, {T}: Create a 0/1 colorless Pest artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NUISANCE_ENGINE, "Nuisance Engine", "{3}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap],
            vec![],
            Effect::create_tokens(artifact_creature_token("Pest", 0, 1), 1),
        )
        .with_text("{2}, {T}: Create a 0/1 colorless Pest artifact creature token."),
    )
}
