use crate::helpers::*;
use crate::ids::KNIGHT_CAPTAIN_OF_EOS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Knight-Captain of Eos: When this creature enters, create two 1/1 white Soldier creature tokens.
// {W}, Sacrifice a Soldier: Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_CAPTAIN_OF_EOS,
        "Knight-Captain of Eos",
        "{4}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ala", token_ids::SOLDIER_1_1_WHITE),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 white Soldier creature tokens."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{W}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Soldier").you_control()),
            ],
            vec![],
            // Rules 615.1a, 611.2c: covers creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        )
        .with_text(
            "{W}, Sacrifice a Soldier: Prevent all combat damage that would be dealt this turn.",
        ),
    )
}
