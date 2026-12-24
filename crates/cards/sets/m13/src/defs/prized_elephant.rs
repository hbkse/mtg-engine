use crate::helpers::*;
use crate::ids::PRIZED_ELEPHANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Prized Elephant: This creature gets +1/+1 as long as you control a Forest.
// {G}: This creature gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIZED_ELEPHANT,
        "Prized Elephant",
        "{3}{W}",
        &["Elephant"],
        3,
        3,
    )
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Forest"), 1),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{G}: This creature gains trample until end of turn."),
    )
}
