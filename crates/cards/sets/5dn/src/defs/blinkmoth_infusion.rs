use crate::helpers::*;
use crate::ids::BLINKMOTH_INFUSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Blinkmoth Infusion: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Untap all artifacts.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINKMOTH_INFUSION, "Blinkmoth Infusion", "{12}{U}{U}")
        .with_ability(Ability::Affinity(artifact()))
        .spell(vec![], Effect::Untap(Objects::Matching(artifact())))
}
