use crate::helpers::*;
use crate::ids::HELLKITE_OVERLORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Hellkite Overlord: Flying, trample, haste
// {R}: This creature gets +1/+0 until end of turn.
// {B}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLKITE_OVERLORD,
        "Hellkite Overlord",
        "{4}{B}{R}{R}{G}",
        &["Dragon"],
        8,
        8,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}{G}: Regenerate this creature."),
    )
}
