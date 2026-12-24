use crate::helpers::*;
use crate::ids::DAWNWING_MARSHAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mana::ManaCost;

// Dawnwing Marshal: Flying. {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNWING_MARSHAL,
        "Dawnwing Marshal",
        "{1}{W}",
        &["Cat", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{4}{W}").unwrap())],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
        .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
    )
}
