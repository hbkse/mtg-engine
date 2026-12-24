use crate::ids::DOGGED_HUNTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dogged Hunter: {T}: Destroy target creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOGGED_HUNTER,
        "Dogged Hunter",
        "{2}{W}",
        &["Human", "Nomad"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().token(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature token."),
    )
}
