use crate::helpers::*;
use crate::ids::TILLER_ENGINE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tiller Engine: Whenever a land you control enters tapped, choose one —
// • Untap that land.
// • Tap target nonland permanent an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TILLER_ENGINE, "Tiller Engine", "{2}", &["Construct"], 1, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered_modal(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control()
                        .tapped(true),
                ),
                None,
                vec![
                    (vec![], Effect::Untap(Objects::Triggering)),
                    (
                        vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                        Effect::Tap(Objects::Target(0)),
                    ),
                ],
                false,
            )
            .with_text("Whenever a land you control enters tapped, choose one —\n• Untap that land.\n• Tap target nonland permanent an opponent controls."),
        )
}
