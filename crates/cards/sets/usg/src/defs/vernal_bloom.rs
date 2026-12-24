use crate::ids::VERNAL_BLOOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, That};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Vernal Bloom: Whenever a Forest is tapped for mana, its controller adds an additional {G}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VERNAL_BLOOM, "Vernal Bloom", "{3}{G}").with_ability(
        // Rule 605.1b: a triggered mana ability; "its controller" is the
        // Forest's.
        Ability::triggered(
            Trigger::TappedForMana(ObjectFilter::permanent().subtype("Forest")),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::add_mana(ManaType::Green)),
            },
        )
        .with_text("Whenever a Forest is tapped for mana, its controller adds an additional {G}."),
    )
}
