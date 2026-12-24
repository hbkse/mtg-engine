use crate::helpers::*;
use crate::ids::TEMUR_RUNEMARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Temur Runemark: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature has trample as long as you control a blue or red permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TEMUR_RUNEMARK,
        "Temur Runemark",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::Blue)
                .color(Color::Red),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
