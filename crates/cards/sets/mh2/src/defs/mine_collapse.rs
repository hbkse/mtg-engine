use crate::ids::MINE_COLLAPSE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mine Collapse: If it's your turn, you may sacrifice a Mountain rather than pay this spell's mana cost.
// Mine Collapse deals 5 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MINE_COLLAPSE, "Mine Collapse", "{3}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: Some(Condition::YourTurn),
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Mountain"),
            )],
            spend_only_mana_from: None,
        })
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::damage(5, 0),
        )
}
