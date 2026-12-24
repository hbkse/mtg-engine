use crate::ids::CINDER_WALL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Cinder Wall: Defender. When this creature blocks, destroy it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CINDER_WALL, "Cinder Wall", "{R}", &["Wall"], 3, 3)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::This)),
            )
            .with_text("When this creature blocks, destroy it at end of combat."),
        )
}
