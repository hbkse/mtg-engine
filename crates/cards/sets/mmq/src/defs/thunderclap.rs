use crate::ids::THUNDERCLAP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thunderclap: You may sacrifice a Mountain rather than pay this spell's mana cost.
// Thunderclap deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDERCLAP, "Thunderclap", "{2}{R}")
        // Rule 118.9: an alternative cost with no mana in it.
        .with_ability(Ability::AlternativeCost {
            cost: ManaCost::default(),
            condition: None,
            additional: vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Mountain"),
            )],
            spend_only_mana_from: None,
        })
        .spell(vec![TargetSpec::creature()], Effect::damage(3, 0))
}
