use crate::helpers::*;
use crate::ids::ELSPETH_STORM_SLAYER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Elspeth, Storm Slayer: If one or more tokens would be created under your control, twice that many of those tokens are created instead.
// +1: Create a 1/1 white Soldier creature token.
// 0: Put a +1/+1 counter on each creature you control. Those creatures gain flying until your next turn.
// −3: Destroy target creature an opponent controls with mana value 3 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ELSPETH_STORM_SLAYER,
        "Elspeth, Storm Slayer",
        "{3}{W}{W}",
        "Elspeth",
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::TokensCreated {
            by: Who::You,
            what: None,
        },
        instead: Instead::Double,
    }))
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("tdm", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("+1: Create a 1/1 white Soldier creature token."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::seq(vec![
                plus_one(Objects::Matching(creatures_you_control()), 1),
                Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::Flying,
                ))),
            ]),
        )
        .with_text("0: Put a +1/+1 counter on each creature you control. Those creatures gain flying until your next turn."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(opponents_creature().min_mana_value(3))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("−3: Destroy target creature an opponent controls with mana value 3 or greater."),
    )
}
