use crate::ids::GOBLIN_GRENADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Grenade: As an additional cost to cast this spell, sacrifice a Goblin.
// Goblin Grenade deals 5 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_GRENADE, "Goblin Grenade", "{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().subtype("Goblin"),
        )))
        .spell(vec![TargetSpec::any_target()], Effect::damage(5, 0))
}
