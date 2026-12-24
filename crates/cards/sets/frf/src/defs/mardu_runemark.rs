use crate::helpers::*;
use crate::ids::MARDU_RUNEMARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Mardu Runemark: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature has first strike as long as you control a white or black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MARDU_RUNEMARK,
        "Mardu Runemark",
        "{2}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::White)
                .color(Color::Black),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
