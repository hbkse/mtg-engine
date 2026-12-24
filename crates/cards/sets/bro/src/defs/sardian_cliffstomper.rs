use crate::helpers::*;
use crate::ids::SARDIAN_CLIFFSTOMPER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::target::ObjectFilter;

// Sardian Cliffstomper: As long as it's your turn and you control four or more Mountains, this creature gets +X/+0, where X is the number of Mountains you control.
pub fn card() -> CardDefinition {
    let mountains = || ObjectFilter::permanent().subtype("Mountain").you_control();
    CardDefinition::creature(
        SARDIAN_CLIFFSTOMPER,
        "Sardian Cliffstomper",
        "{1}{R}",
        &["Minotaur", "Barbarian"],
        0,
        4,
    )
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            control_at_least(ObjectFilter::permanent().subtype("Mountain"), 4),
        ]),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: count(mountains()),
            toughness: Amount::Fixed(0),
        },
    ))
}
