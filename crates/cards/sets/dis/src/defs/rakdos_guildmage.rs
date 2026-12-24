use crate::helpers::*;
use crate::ids::RAKDOS_GUILDMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rakdos Guildmage: ({B/R} can be paid with either {B} or {R}.)
// {3}{B}, Discard a card: Target creature gets -2/-2 until end of turn.
// {3}{R}: Create a 2/1 red Goblin creature token with haste. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKDOS_GUILDMAGE,
        "Rakdos Guildmage",
        "{B/R}{B/R}",
        &["Zombie", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{B}"),
                Cost::DiscardCard,
            ],
            vec![TargetSpec::creature()],
            Effect::pump(0, -2, -2),
        )
        .with_text("{3}{B}, Discard a card: Target creature gets -2/-2 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("rvr", token_ids::GOBLIN_2_1_RED_HASTE), 1).named("created"),
                // Rule 603.7c: the token created, fixed now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
        .with_text("{3}{R}: Create a 2/1 red Goblin creature token with haste. Exile it at the beginning of the next end step."),
    )
}
