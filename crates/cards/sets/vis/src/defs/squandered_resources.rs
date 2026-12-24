use crate::ids::SQUANDERED_RESOURCES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Squandered Resources: Sacrifice a land: Add one mana of any type the sacrificed land could produce.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SQUANDERED_RESOURCES, "Squandered Resources", "{B}{G}")
        .with_ability(Ability::mana_ability(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
            )],
            Effect::produce(ManaProduce::could_produce_of(
                Objects::PermanentsPaidForCost,
                false,
            )),
        ))
}
