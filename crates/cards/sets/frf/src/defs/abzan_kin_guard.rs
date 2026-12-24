use crate::helpers::*;
use crate::ids::ABZAN_KIN_GUARD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Abzan Kin-Guard: This creature has lifelink as long as you control a white or black permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABZAN_KIN_GUARD,
        "Abzan Kin-Guard",
        "{3}{G}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .with_ability(self_static(
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::White)
                .color(Color::Black),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
        },
    ))
}
