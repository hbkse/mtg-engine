use crate::helpers::*;
use crate::ids::VRASKA_SWARMS_EMINENCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Vraska, Swarm's Eminence: Whenever a creature you control with deathtouch deals damage to a player or planeswalker, put a +1/+1 counter on that creature.
// −2: Create a 1/1 black Assassin creature token with deathtouch and "Whenever this token deals damage to a planeswalker, destroy that planeswalker."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        VRASKA_SWARMS_EMINENCE,
        "Vraska, Swarm's Eminence",
        "{2}{B/G}{B/G}",
        "Vraska",
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Damage to a player, or to an object that's a planeswalker
            // (one that's also a creature included): not damage to any
            // other object. "That creature" is the source.
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control().with_keyword(Keyword::Deathtouch))
                    .without(EventPredicate::Object(
                        ObjectFilter::permanent().not_type(CardType::Planeswalker),
                    )),
            ),
            vec![],
            plus_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control with deathtouch deals damage to a player or planeswalker, put a +1/+1 counter on that creature."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::create_tokens(
                token(
                    "war",
                    token_ids::ASSASSIN_1_1_BLACK_DEATHTOUCH_WHENEVER_THIS_CREATURE,
                ),
                1,
            ),
        )
        .with_text("−2: Create a 1/1 black Assassin creature token with deathtouch and \"Whenever this token deals damage to a planeswalker, destroy that planeswalker.\""),
    )
}
