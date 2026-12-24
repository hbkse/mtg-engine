use crate::ids::VANDALBLAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vandalblast: Destroy target artifact you don't control.
// Overload {4}{R} (You may cast this spell for its overload cost. If you do, change "target" in its text to "each.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VANDALBLAST, "Vandalblast", "{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_overload(
            "{4}{R}",
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )),
        )
}
