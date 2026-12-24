use crate::ids::VERTIGO_SPAWN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Vertigo Spawn: Defender (This creature can't attack.)
// Whenever this creature blocks a creature, tap that creature. That creature doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VERTIGO_SPAWN,
        "Vertigo Spawn",
        "{1}{U}",
        &["Illusion"],
        0,
        3,
    )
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
            Effect::seq(vec![
                Effect::Tap(Objects::Triggering),
                Effect::doesnt_untap_during_next_untap_step(Objects::Triggering, None),
            ]),
        )
        .with_text("Whenever this creature blocks a creature, tap that creature. That creature doesn't untap during its controller's next untap step."),
    )
}
