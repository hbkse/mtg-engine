use crate::helpers::*;
use crate::ids::YOU_LOOK_UPON_THE_TARRASQUE;
use mtg_engine_core::ability::{Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// You Look Upon the Tarrasque: Choose one —
// • Run and Hide — Prevent all combat damage that would be dealt to you and creatures you control this turn.
// • Gather Your Courage — Target creature gets +5/+5 and gains indestructible until end of turn. All creatures your opponents control able to block that creature this turn do so.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOU_LOOK_UPON_THE_TARRASQUE,
        "You Look Upon the Tarrasque",
        "{4}{G}",
    )
    .modal(vec![
        (
            vec![],
            // Rule 615.1a: judged as the damage would be dealt (creatures
            // you control then).
            Effect::this_turn_only(StaticAbility::Prevent {
                combat: Some(true),
                to: Some(creatures_you_control()),
                to_player: Some(Who::You),
                from: None,
                amount: Default::default(),
                then: None,
            }),
        ),
        (
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 5, 5),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
                // Rules 509.1c, 611.2c: a requirement for each creature
                // your opponents control, later arrivals too.
                Effect::must_block(Objects::Matching(opponents_creatures()), Objects::Target(0)),
            ]),
        ),
    ])
}
