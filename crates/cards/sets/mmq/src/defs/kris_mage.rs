use crate::helpers::*;
use crate::ids::KRIS_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kris Mage: {R}, {T}, Discard a card: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRIS_MAGE,
        "Kris Mage",
        "{R}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{R}, {T}, Discard a card: This creature deals 1 damage to any target."),
    )
}
