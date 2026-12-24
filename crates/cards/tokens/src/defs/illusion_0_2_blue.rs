use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

/// A 0/2 blue Illusion creature token with "Whenever this creature blocks a
/// creature, that creature doesn't untap during its controller's next untap
/// step."
pub fn token() -> CardDefinition {
    creature("Illusion", &[Color::Blue], &["Illusion"], 0, 2).with_ability(
        // The blocked creature is what the event is about (509.3b).
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
        )
        .with_text("Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step."),
    )
}
