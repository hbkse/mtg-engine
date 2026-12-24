use crate::helpers::*;
use crate::ids::CRYSTALLINE_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Crystalline Armor: Enchant creature
// Enchanted creature gets +1/+1 for each land you control and has trample.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };

    CardDefinition::aura(
        CRYSTALLINE_ARMOR,
        "Crystalline Armor",
        "{3}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: lands(),
        toughness: lands(),
    }))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
}
