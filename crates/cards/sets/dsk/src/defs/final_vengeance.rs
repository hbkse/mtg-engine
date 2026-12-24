use crate::ids::FINAL_VENGEANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Final Vengeance: As an additional cost to cast this spell, sacrifice a creature or enchantment.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FINAL_VENGEANCE, "Final Vengeance", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::creature()
                .with_type(CardType::Enchantment)
                .you_control(),
        )))
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
