use crate::helpers::*;
use crate::ids::TWO_HEADED_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Two-Headed Dragon: Flying. Menace.
// This creature can block an additional creature each combat.
// {1}{R}: This creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWO_HEADED_DRAGON,
        "Two-Headed Dragon",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying, Menace])
    // Rule 509.1b: a rules change allowing an extra block.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::block_additional(1),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{1}{R}: This creature gets +2/+0 until end of turn."),
    )
}
