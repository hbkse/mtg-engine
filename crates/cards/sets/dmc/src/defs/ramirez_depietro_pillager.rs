use crate::helpers::*;
use crate::ids::RAMIREZ_DEPIETRO_PILLAGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Ramirez DePietro, Pillager: When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens.
// Whenever one or more Pirates you control deal combat damage to a player, exile the top card of that player's library. You may cast that card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMIREZ_DEPIETRO_PILLAGER,
        "Ramirez DePietro, Pillager",
        "{2}{U}{B}",
        &["Human", "Pirate"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            lose(2, PlayerRef::Controller),
            Effect::create_tokens(token("dmu", token_ids::TREASURE), 2),
        ]))
        .with_text("When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens."),
    )
    .with_ability(
        // Rule 603.2c: once for the Pirates' damage dealt together.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Pirate").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms::default(),
                },
            ]),
        )
        .with_text("Whenever one or more Pirates you control deal combat damage to a player, exile the top card of that player's library. You may cast that card for as long as it remains exiled."),
    )
}
