use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Objects};
use mtg_engine_core::target::ObjectFilter;

/// Virtuous: a colorless Aura Role enchantment token with enchant creature
/// and "Enchanted creature gets +1/+1 for each enchantment you control."
pub fn token() -> CardDefinition {
    let enchantments = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        ),
        what: Aggregate::Count,
    };
    CardDefinition::role_token("Virtuous").with_ability(Ability::Static(
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: enchantments(),
            toughness: enchantments(),
        },
    ))
}
