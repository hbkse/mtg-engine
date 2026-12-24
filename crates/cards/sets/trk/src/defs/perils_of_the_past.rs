use crate::ids::PERILS_OF_THE_PAST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Perils of the Past: Choose one —
// • Use the Relic — Target creature gets +3/+2 until end of turn.
// • Destroy the Relic — Destroy target artifact.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PERILS_OF_THE_PAST, "Perils of the Past", "{1}{R}").modal(vec![
        (vec![TargetSpec::creature()], Effect::pump(0, 3, 2)),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
