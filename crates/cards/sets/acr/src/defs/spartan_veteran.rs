use crate::helpers::*;
use crate::ids::SPARTAN_VETERAN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Spartan Veteran: During your turn, this creature has first strike. (It deals combat damage before creatures without first strike.)
// {2}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPARTAN_VETERAN,
        "Spartan Veteran",
        "{R}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
}
