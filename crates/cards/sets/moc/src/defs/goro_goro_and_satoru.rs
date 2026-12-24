use crate::helpers::*;
use crate::ids::GORO_GORO_AND_SATORU;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Goro-Goro and Satoru: Whenever one or more creatures you control that entered this turn deal combat damage to a player, create a 5/5 red Dragon Spirit creature token with flying.
// {1}{R}: Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORO_GORO_AND_SATORU,
        "Goro-Goro and Satoru",
        "{U}{B}{R}",
        &["Goblin", "Human"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::DamageDealt)
                    .source(creatures_you_control().entered_zone_this_turn())
                    .by(Who::Any)
                    .with(EventPredicate::Combat(true)),
            ),
            vec![],
            Effect::create_tokens(token("neo", token_ids::DRAGON_SPIRIT_5_5_RED), 1),
        )
        .with_text("Whenever one or more creatures you control that entered this turn deal combat damage to a player, create a 5/5 red Dragon Spirit creature token with flying."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
        )
        .with_text("{1}{R}: Creatures you control gain haste until end of turn."),
    )
}
