use crate::ids::GOLDENGLOW_MOTH;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Goldenglow Moth: Flying
// Whenever this creature blocks, you may gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDENGLOW_MOTH, "Goldenglow Moth", "{W}", &["Insect"], 0, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                // Rule 509.3a: once, however many creatures it blocks.
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::gain_life(4)),
                },
            )
            .with_text("Whenever this creature blocks, you may gain 4 life."),
        )
}
