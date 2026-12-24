use crate::ids::FINAL_PAYMENT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Final Payment: As an additional cost to cast this spell, pay 5 life or sacrifice a creature or enchantment.
// Destroy target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FINAL_PAYMENT, "Final Payment", "{W}{B}")
        .with_ability(Ability::AdditionalCost(Cost::OneOf(vec![
            Cost::PayLife(5),
            Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Creature, CardType::Enchantment])
                    .you_control(),
            ),
        ])))
        .spell(
            vec![TargetSpec::creature()],
            Effect::Destroy(Objects::Target(0)),
        )
}
