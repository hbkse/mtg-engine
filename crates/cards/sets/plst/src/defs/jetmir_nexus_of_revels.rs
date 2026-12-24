use crate::helpers::*;
use crate::ids::JETMIR_NEXUS_OF_REVELS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Jetmir, Nexus of Revels: Creatures you control get +1/+0 and have vigilance as long as you control three or more creatures.
// Creatures you control also get +1/+0 and have trample as long as you control six or more creatures.
// Creatures you control also get +1/+0 and have double strike as long as you control nine or more creatures.
pub fn card() -> CardDefinition {
    let tier = |n: i32, keyword: Keyword| {
        vec![
            Ability::as_long_as(
                control_at_least(creatures_you_control(), n),
                StaticAbility::ModifyPowerToughness {
                    filter: creatures_you_control(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            ),
            Ability::as_long_as(
                control_at_least(creatures_you_control(), n),
                StaticAbility::GrantAbility {
                    filter: creatures_you_control(),
                    ability: Box::new(Ability::Keyword(keyword)),
                },
            ),
        ]
    };
    let mut card = CardDefinition::creature(
        JETMIR_NEXUS_OF_REVELS,
        "Jetmir, Nexus of Revels",
        "{1}{R}{G}{W}",
        &["Cat", "Demon"],
        5,
        4,
    )
    .legendary();
    for (n, keyword) in [
        (3, Keyword::Vigilance),
        (6, Keyword::Trample),
        (9, Keyword::DoubleStrike),
    ] {
        for ability in tier(n, keyword) {
            card = card.with_ability(ability);
        }
    }
    card
}
