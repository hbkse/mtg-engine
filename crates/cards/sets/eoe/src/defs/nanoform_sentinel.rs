use crate::ids::NANOFORM_SENTINEL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nanoform Sentinel: Whenever this creature becomes tapped, untap another target permanent. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NANOFORM_SENTINEL,
        "Nanoform Sentinel",
        "{2}{U}",
        &["Robot"],
        3,
        2,
    )
    .also_type(Artifact)
    .with_ability(
        Ability::triggered_once_per_turn(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::object(ObjectFilter::permanent().other())],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("Whenever this creature becomes tapped, untap another target permanent. This ability triggers only once each turn."),
    )
}
