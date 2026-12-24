use crate::ids::AETHER_MEMBRANE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Aether Membrane: Defender, reach (This creature can block creatures with flying.)
// Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_MEMBRANE,
        "Aether Membrane",
        "{1}{R}{R}",
        &["Wall"],
        0,
        5,
    )
    .with_keywords(&[Keyword::Defender, Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                blocked: None,
            },
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks a creature, return that creature to its owner's hand at end of combat."),
    )
}
