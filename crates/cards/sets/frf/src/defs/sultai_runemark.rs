use crate::helpers::*;
use crate::ids::SULTAI_RUNEMARK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sultai Runemark: Enchant creature
// Enchanted creature gets +2/+2.
// Enchanted creature has deathtouch as long as you control a green or blue permanent.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SULTAI_RUNEMARK,
        "Sultai Runemark",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::as_long_as(
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::Green)
                .color(Color::Blue),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::Keyword(Keyword::Deathtouch)),
        },
    ))
}
