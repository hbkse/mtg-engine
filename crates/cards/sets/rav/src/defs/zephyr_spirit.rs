use crate::ids::ZEPHYR_SPIRIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Zephyr Spirit: When this creature blocks, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ZEPHYR_SPIRIT, "Zephyr Spirit", "{5}{U}", &["Spirit"], 0, 6)
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("When this creature blocks, return it to its owner's hand."),
        )
}
