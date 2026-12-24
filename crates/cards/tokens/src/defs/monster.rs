use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

/// Monster (rule 111.10k): a colorless Aura Role enchantment token with
/// enchant creature and "Enchanted creature gets +1/+1 and has trample."
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Monster")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
