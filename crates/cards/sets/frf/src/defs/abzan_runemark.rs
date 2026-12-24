use crate::helpers::*;
use crate::ids::ABZAN_RUNEMARK;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Abzan Runemark: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature has vigilance as long as you control a black or green permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ABZAN_RUNEMARK,
        "Abzan Runemark",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .you_control()
                    .color(Color::Black)
                    .color(Color::Green),
            ),
            n: 1,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
}
