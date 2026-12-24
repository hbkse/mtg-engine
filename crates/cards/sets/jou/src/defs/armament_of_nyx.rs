use crate::ids::ARMAMENT_OF_NYX;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Armament of Nyx: Enchant creature
// Enchanted creature has double strike as long as it's an enchantment. Otherwise, prevent all damage that would be dealt by enchanted creature. (A creature with double strike deals both first-strike and regular combat damage.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ARMAMENT_OF_NYX,
        "Armament of Nyx",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    // Rule 613 (continuously checked): the enchanted creature is judged
    // as an enchantment each time the ability applies.
    .with_ability(Ability::grant(
        ObjectFilter::attached().with_type(CardType::Enchantment),
        Keyword::DoubleStrike,
    ))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: None,
        from: Some(ObjectFilter::attached().not_type(CardType::Enchantment)),
        to_player: None,
        amount: Default::default(),
    }))
}
