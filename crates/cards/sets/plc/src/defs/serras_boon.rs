use crate::ids::SERRAS_BOON;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Serra's Boon: Enchant creature
// Enchanted creature gets +1/+2 as long as it's white. Otherwise, it gets -2/-1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SERRAS_BOON,
        "Serra's Boon",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().color(Color::White),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().not_color(Color::White),
        power: Amount::Fixed(-2),
        toughness: Amount::Fixed(-1),
    }))
}
