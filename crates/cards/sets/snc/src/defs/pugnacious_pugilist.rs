use crate::helpers::*;
use crate::ids::PUGNACIOUS_PUGILIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pugnacious Pugilist: Whenever this creature attacks, create a tapped and attacking 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any target."
// Blitz {3}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PUGNACIOUS_PUGILIST,
        "Pugnacious Pugilist",
        "{3}{R}{R}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::create_tokens(token("snc", token_ids::DEVIL), 1).tokens_tapped().named("created"),
            // Rule 508.4: it enters attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever this creature attacks, create a tapped and attacking 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
    )
    .blitz("{3}{R}")
}
