use crate::helpers::*;
use crate::ids::ASSASSINS_INK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assassin's Ink: This spell costs {1} less to cast if you control an artifact and {1} less to cast if you control an enchantment.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASSASSINS_INK, "Assassin's Ink", "{2}{B}{B}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().with_type(CardType::Artifact),
                1,
            )),
        })
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(control_at_least(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
                1,
            )),
        })
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
}
