use crate::helpers::*;
use crate::ids::MISCHIEVOUS_CHIMERA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Mischievous Chimera: Flying
// Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to each opponent. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISCHIEVOUS_CHIMERA,
        "Mischievous Chimera",
        "{U}{R}",
        &["Chimera"],
        2,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            first_spell_on_opponents_turn(),
            vec![],
            Effect::seq(vec![damage_each_opponent(1), Effect::scry(1)]),
        )
        .with_text("Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to each opponent. Scry 1."),
    )
}
