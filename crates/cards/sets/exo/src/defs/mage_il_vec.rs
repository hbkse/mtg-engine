use crate::ids::MAGE_IL_VEC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mage il-Vec: {T}, Discard a card at random: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGE_IL_VEC,
        "Mage il-Vec",
        "{2}{R}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::DiscardAtRandom],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{T}, Discard a card at random: This creature deals 1 damage to any target."),
    )
}
