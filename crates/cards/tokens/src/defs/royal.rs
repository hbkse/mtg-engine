use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// Royal (rule 111.10m): a colorless Aura Role enchantment token with
/// enchant creature and "Enchanted creature gets +1/+1 and has ward {1}."
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Royal")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        }))
}
