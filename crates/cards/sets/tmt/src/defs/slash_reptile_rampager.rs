use crate::helpers::*;
use crate::ids::SLASH_REPTILE_RAMPAGER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Slash, Reptile Rampager: Alliance — Whenever another creature you control enters, Slash deals 2 damage to each opponent.
// Whenever Slash attacks, create a 2/2 red Mutant creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLASH_REPTILE_RAMPAGER,
        "Slash, Reptile Rampager",
        "{3}{R}{R}",
        &["Mutant", "Berserker", "Turtle"],
        7,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], damage_each_opponent(2))
            .with_text("Alliance — Whenever another creature you control enters, Slash deals 2 damage to each opponent."),
    )
    .with_ability(
        Ability::when_attacks(Effect::create_tokens(token("tmt", token_ids::MUTANT_2_2_RED), 1))
            .with_text("Whenever Slash attacks, create a 2/2 red Mutant creature token."),
    )
}
