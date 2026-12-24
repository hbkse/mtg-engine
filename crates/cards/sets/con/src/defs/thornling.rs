use crate::helpers::*;
use crate::ids::THORNLING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Thornling: {G}: This creature gains haste until end of turn.
// {G}: This creature gains trample until end of turn.
// {G}: This creature gains indestructible until end of turn.
// {1}: This creature gets +1/-1 until end of turn.
// {1}: This creature gets -1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let gain = |k: Keyword, name: &str| {
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, k),
        )
        .with_text(&format!(
            "{{G}}: This creature gains {name} until end of turn."
        ))
    };
    let shift = |p: i32, t: i32, text: &str| {
        Ability::activated(
            vec![mana("{1}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(p),
                toughness: Amount::Fixed(t),
            },
        )
        .with_text(text)
    };
    CardDefinition::creature(
        THORNLING,
        "Thornling",
        "{3}{G}{G}",
        &["Elemental", "Shapeshifter"],
        4,
        4,
    )
    .with_ability(gain(Keyword::Haste, "haste"))
    .with_ability(gain(Keyword::Trample, "trample"))
    .with_ability(gain(Keyword::Indestructible, "indestructible"))
    .with_ability(shift(
        1,
        -1,
        "{1}: This creature gets +1/-1 until end of turn.",
    ))
    .with_ability(shift(
        -1,
        1,
        "{1}: This creature gets -1/+1 until end of turn.",
    ))
}
