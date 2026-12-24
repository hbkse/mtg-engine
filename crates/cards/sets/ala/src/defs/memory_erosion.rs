use crate::ids::MEMORY_EROSION;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Memory Erosion: Whenever an opponent casts a spell, that player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MEMORY_EROSION, "Memory Erosion", "{1}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            // Its caster is its controller.
            Effect::Mill {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(2),
            },
        )
        .with_text("Whenever an opponent casts a spell, that player mills two cards."),
    )
}
