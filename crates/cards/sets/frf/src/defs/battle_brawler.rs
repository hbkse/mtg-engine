use crate::helpers::*;
use crate::ids::BATTLE_BRAWLER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Battle Brawler: As long as you control a red or white permanent, this creature gets +1/+0 and has first strike.
pub fn card() -> CardDefinition {
    let red_or_white = || {
        you_control_one(
            ObjectFilter::permanent()
                .color(Color::Red)
                .color(Color::White),
        )
    };
    CardDefinition::creature(
        BATTLE_BRAWLER,
        "Battle Brawler",
        "{1}{B}",
        &["Orc", "Warrior"],
        2,
        2,
    )
    .with_ability(self_static(
        red_or_white(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(self_static(
        red_or_white(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
}
