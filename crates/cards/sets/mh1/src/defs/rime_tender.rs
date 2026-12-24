use crate::ids::RIME_TENDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rime Tender: {T}: Untap another target snow permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RIME_TENDER,
        "Rime Tender",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_supertype(Supertype::Snow)
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().supertype(Supertype::Snow).other(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target snow permanent."),
    )
}
