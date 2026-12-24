use crate::helpers::*;
use crate::ids::JUND_BATTLEMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Jund Battlemage: {B}, {T}: Target player loses 1 life.
// {G}, {T}: Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUND_BATTLEMAGE,
        "Jund Battlemage",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{B}, {T}: Target player loses 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("ala", token_ids::SAPROLING), 1),
        )
        .with_text("{G}, {T}: Create a 1/1 green Saproling creature token."),
    )
}
