use crate::ids::PURE_SIMPLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pure // Simple
// Pure ({1}{R}{G}, Sorcery): Destroy target multicolored permanent.
// Simple ({1}{G}{W}, Sorcery): Destroy all Auras and Equipment.
pub fn card() -> CardDefinition {
    let id = PURE_SIMPLE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Pure", "{1}{R}{G}").spell(
            vec![TargetSpec::object(ObjectFilter::permanent().multicolored())],
            Effect::Destroy(Objects::Target(0)),
        ),
        CardDefinition::sorcery(id, "Simple", "{1}{G}{W}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Aura")
                    .subtype("Equipment"),
            )),
        ),
    )
}
