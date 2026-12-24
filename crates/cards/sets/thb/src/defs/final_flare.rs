use crate::ids::FINAL_FLARE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Final Flare: As an additional cost to cast this spell, sacrifice a creature or enchantment.
// Final Flare deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_FLARE, "Final Flare", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::creature(),
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            ]),
        )))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
