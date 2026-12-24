use crate::helpers::*;
use crate::ids::BLOOD_CURSED_KNIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Blood-Cursed Knight: As long as you control an enchantment, this creature gets +1/+1 and has lifelink. (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    let enchantment = || {
        you_control_one(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .you_control(),
        )
    };
    CardDefinition::creature(
        BLOOD_CURSED_KNIGHT,
        "Blood-Cursed Knight",
        "{1}{W}{B}",
        &["Vampire", "Knight"],
        3,
        2,
    )
    .with_ability(self_static(
        enchantment(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(self_static(
        enchantment(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
