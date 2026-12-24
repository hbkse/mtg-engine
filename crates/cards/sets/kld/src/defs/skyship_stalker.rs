use crate::helpers::*;
use crate::ids::SKYSHIP_STALKER;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{FirstStrike, Flying, Haste},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Skyship Stalker: Flying
// {R}: This creature gets +1/+0 until end of turn.
// {R}: This creature gains first strike until end of turn.
// {R}: This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHIP_STALKER,
        "Skyship Stalker",
        "{2}{R}{R}",
        &["Cat", "Dragon"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, FirstStrike),
        )
        .with_text("{R}: This creature gains first strike until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Haste),
        )
        .with_text("{R}: This creature gains haste until end of turn."),
    )
}
