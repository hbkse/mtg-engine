use crate::helpers::*;
use crate::ids::MARSHAL_OF_ZHALFIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marshal of Zhalfir: Other Knights you control get +1/+1.
// {W}{U}, {T}: Tap another target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARSHAL_OF_ZHALFIR,
        "Marshal of Zhalfir",
        "{W}{U}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Knight")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}"), Cost::Tap],
            vec![TargetSpec::creature().other()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{W}{U}, {T}: Tap another target creature."),
    )
}
