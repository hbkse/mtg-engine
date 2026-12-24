use crate::ids::SARKHANS_RESOLVE;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sarkhan's Resolve: Choose one —
// • Target creature gets +3/+3 until end of turn.
// • Destroy target creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SARKHANS_RESOLVE, "Sarkhan's Resolve", "{1}{G}").modal(vec![
        (vec![TargetSpec::creature()], Effect::pump(0, 3, 3)),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
