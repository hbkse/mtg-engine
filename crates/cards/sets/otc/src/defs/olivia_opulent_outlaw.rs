use crate::helpers::*;
use crate::ids::OLIVIA_OPULENT_OUTLAW;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Olivia, Opulent Outlaw: Flying, lifelink
// Whenever one or more outlaws you control deal combat damage to a player, create a Treasure token. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// {3}, Sacrifice two Treasures: Put two +1/+1 counters on each creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let sacrifice_treasure =
        || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure").you_control());
    CardDefinition::creature(
        OLIVIA_OPULENT_OUTLAW,
        "Olivia, Opulent Outlaw",
        "{1}{R}{W}{B}",
        &["Vampire", "Assassin"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Lifelink])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the damage dealt together.
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(outlaws_you_control()),
            ),
            vec![],
            Effect::create_tokens(token("snc", token_ids::TREASURE), 1),
        )
        .with_text("Whenever one or more outlaws you control deal combat damage to a player, create a Treasure token."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}"), sacrifice_treasure(), sacrifice_treasure()],
            vec![],
            plus_one(Objects::Matching(creatures_you_control()), 2),
        )
        .with_text("{3}, Sacrifice two Treasures: Put two +1/+1 counters on each creature you control. Activate only as a sorcery."),
    )
}
