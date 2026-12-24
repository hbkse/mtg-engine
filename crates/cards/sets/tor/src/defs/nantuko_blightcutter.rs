use crate::helpers::*;
use crate::ids::NANTUKO_BLIGHTCUTTER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Nantuko Blightcutter: Protection from black
// Threshold — This creature gets +1/+1 for each black permanent your opponents control as long as there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    let theirs = || {
        count(
            ObjectFilter::permanent()
                .color(Color::Black)
                .opponent_controls(),
        )
    };
    CardDefinition::creature(
        NANTUKO_BLIGHTCUTTER,
        "Nantuko Blightcutter",
        "{2}{G}",
        &["Insect", "Druid"],
        2,
        2,
    )
    .with_ability(protection_from(Color::Black))
    .with_ability(Ability::as_long_as(
        threshold(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: theirs(),
            toughness: theirs(),
        },
    ))
}
