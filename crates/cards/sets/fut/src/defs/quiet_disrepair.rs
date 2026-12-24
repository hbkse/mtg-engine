use crate::ids::QUIET_DISREPAIR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Quiet Disrepair: Enchant artifact or enchantment
// At the beginning of your upkeep, choose one —
// • Destroy enchanted permanent.
// • You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        QUIET_DISREPAIR,
        "Quiet Disrepair",
        "{1}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Enchantment]),
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                (vec![], Effect::Destroy(Objects::Attached)),
                (vec![], Effect::gain_life(2)),
            ],
            false,
        )
        .with_text("At the beginning of your upkeep, choose one —\n• Destroy enchanted permanent.\n• You gain 2 life."),
    )
}
