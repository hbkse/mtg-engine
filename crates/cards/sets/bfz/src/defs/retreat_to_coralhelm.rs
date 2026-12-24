use crate::helpers::*;
use crate::ids::RETREAT_TO_CORALHELM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Retreat to Coralhelm: Landfall — Whenever a land you control enters, choose one —
// • You may tap or untap target creature.
// • Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RETREAT_TO_CORALHELM, "Retreat to Coralhelm", "{2}{U}")
        .with_ability(
            Ability::triggered_modal(
                landfall(),
                None,
                vec![
                    (
                        vec![TargetSpec::creature()],
                        Effect::Optional {
                            effect: Box::new(Effect::ChoiceOf(vec![
                                Effect::Tap(Objects::Target(0)),
                                Effect::Untap(Objects::Target(0)),
                            ])),
                        },
                    ),
                    (vec![], Effect::scry(1)),
                ],
                false,
            )
            .with_text("Landfall — Whenever a land you control enters, choose one —\n• You may tap or untap target creature.\n• Scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
        )
}
