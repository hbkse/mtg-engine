use crate::ids::TECTONIC_INSTABILITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, That};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Tectonic Instability: Whenever a land enters, tap all lands its controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TECTONIC_INSTABILITY, "Tectonic Instability", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().with_type(CardType::Land)),
                vec![],
                // Its controller as it is or
                // last existed (608.2h).
                Effect::Tap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .controlled_by(ControllerFilter::ControllerOf(That::Triggering)),
                )),
            )
            .with_text("Whenever a land enters, tap all lands its controller controls."),
        )
}
