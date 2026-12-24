use crate::helpers::*;
use crate::ids::BARROW_NAUGHTY;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Lifelink},
    StaticAbility,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Barrow Naughty: Flying
// This creature has lifelink as long as you control another Faerie.
// {2}{B}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARROW_NAUGHTY,
        "Barrow Naughty",
        "{1}{B}",
        &["Faerie"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(self_static(
        you_control_one(
            ObjectFilter::permanent()
                .subtype("Faerie")
                .you_control()
                .other(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
    .with_ability(
        Ability::activated(vec![mana("{2}{B}")], vec![], Effect::pump_self(1, 0))
            .with_text("{2}{B}: This creature gets +1/+0 until end of turn."),
    )
}
