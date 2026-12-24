use crate::ids::WALL_OF_TEARS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Wall of Tears: Defender (This creature can't attack.)
// Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_TEARS, "Wall of Tears", "{1}{U}", &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: None,
                },
                vec![],
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::ReturnToHand(Objects::Triggering),
                ),
            )
            .with_text("Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat."),
        )
}
