use crate::helpers::*;
use crate::ids::DREAMSTALKER_MANTICORE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Dreamstalker Manticore: Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMSTALKER_MANTICORE,
        "Dreamstalker Manticore",
        "{2}{R}",
        &["Manticore"],
        4,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to any target."),
    )
}
