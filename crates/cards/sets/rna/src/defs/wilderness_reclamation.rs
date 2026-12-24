use crate::ids::WILDERNESS_RECLAMATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wilderness Reclamation: At the beginning of your end step, untap all lands you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WILDERNESS_RECLAMATION, "Wilderness Reclamation", "{3}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::Untap(Objects::Matching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                )),
            )
            .with_text("At the beginning of your end step, untap all lands you control."),
        )
}
