use crate::helpers::*;
use crate::ids::MINOTAUR_TACTICIAN;
use mtg_engine_core::ability::{Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Minotaur Tactician: Haste
// This creature gets +1/+1 as long as you control a white creature.
// This creature gets +1/+1 as long as you control a blue creature.
pub fn card() -> CardDefinition {
    let bonus = |color: Color| {
        self_static(
            you_control_one(ObjectFilter::creature().color(color).you_control()),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
        )
    };
    CardDefinition::creature(
        MINOTAUR_TACTICIAN,
        "Minotaur Tactician",
        "{3}{R}",
        &["Minotaur"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(bonus(Color::White))
    .with_ability(bonus(Color::Blue))
}
