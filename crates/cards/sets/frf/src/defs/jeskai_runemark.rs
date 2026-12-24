use crate::helpers::*;
use crate::ids::JESKAI_RUNEMARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Jeskai Runemark: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature has flying as long as you control a red or white permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        JESKAI_RUNEMARK,
        "Jeskai Runemark",
        "{2}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::Red)
                .color(Color::White),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
