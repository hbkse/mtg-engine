use crate::helpers::*;
use crate::ids::KRENKO_MOB_BOSS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Krenko, Mob Boss: {T}: Create X 1/1 red Goblin creature tokens, where X is the number of Goblins you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRENKO_MOB_BOSS,
        "Krenko, Mob Boss",
        "{2}{R}{R}",
        &["Goblin", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::activated(
        vec![Cost::Tap],
        vec![],
        Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("fdn", token_ids::GOBLIN_1_1_RED)),
            count: Amount::Aggregate {
                over: Objects::Matching(
                    ObjectFilter::permanent().subtype("Goblin").you_control(),
                ),
                what: Aggregate::Count,
            },
            tapped: false,
            counters: vec![],
            attached_to: None,
        },
    ).with_text("{T}: Create X 1/1 red Goblin creature tokens, where X is the number of Goblins you control."))
}
