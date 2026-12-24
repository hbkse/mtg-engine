use crate::ids::WALL_OF_FROST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Wall of Frost: Defender
// Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_FROST, "Wall of Frost", "{1}{U}{U}", &["Wall"], 0, 7)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                // Rule 509.3b.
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
