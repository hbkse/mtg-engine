use crate::ids::CALLAPHE_BELOVED_OF_THE_SEA;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Callaphe, Beloved of the Sea: Callaphe's power is equal to your devotion to blue.
// Creatures and enchantments you control have "Spells your opponents cast that target this permanent cost {1} more to cast."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLAPHE_BELOVED_OF_THE_SEA,
        "Callaphe, Beloved of the Sea",
        "{1}{U}{U}",
        &["Demigod"],
        0,
        3,
    )
    .legendary()
    .also_type(CardType::Enchantment)
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: Amount::Devotion(vec![Color::Blue]),
            toughness: Amount::Fixed(3),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent()
            .any_type(&[CardType::Creature, CardType::Enchantment])
            .you_control(),
        ability: Box::new(Ability::Static(StaticAbility::TargetingThisCostsMore {
            casters: Who::Opponent,
            amount: 1,
        })),
    }))
}
