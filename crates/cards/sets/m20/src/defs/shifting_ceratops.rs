use crate::helpers::*;
use crate::ids::SHIFTING_CERATOPS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shifting Ceratops: This spell can't be countered.
// Protection from blue (This creature can't be blocked, targeted, dealt damage, enchanted, or equipped by anything blue.)
// {G}: This creature gains your choice of reach, trample, or haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIFTING_CERATOPS,
        "Shifting Ceratops",
        "{2}{G}{G}",
        &["Dinosaur"],
        5,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Blue),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::This, Reach),
                Effect::gain_keyword(Objects::This, Trample),
                Effect::gain_keyword(Objects::This, Haste),
            ]),
        )
        .with_text(
            "{G}: This creature gains your choice of reach, trample, or haste until end of turn.",
        ),
    )
}
