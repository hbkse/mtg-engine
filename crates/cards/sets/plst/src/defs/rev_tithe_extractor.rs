use crate::helpers::*;
use crate::ids::REV_TITHE_EXTRACTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Rev, Tithe Extractor: Whenever you attack, target creature gains deathtouch until end of turn.
// Whenever one or more creatures you control deal combat damage to a player, create a Treasure token, then look at the top card of that player's library and exile it face down. You may cast that card for as long as it remains exiled. (A Treasure token is an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REV_TITHE_EXTRACTOR,
        "Rev, Tithe Extractor",
        "{3}{B}",
        &["Human", "Rogue"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text("Whenever you attack, target creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("plst", token_ids::TREASURE), 1),
                // Rule 406.3: exiled face down, looked at for as long as it stays so.
                Effect::ExileFaceDown(Objects::TopOfLibrary {
                    of: PlayerRef::Triggering,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                Effect::MayLookWhileExiled {
                    what: Objects::named("exiled"),
                    player: PlayerRef::Controller,
                },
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
        .with_text("Whenever one or more creatures you control deal combat damage to a player, create a Treasure token, then look at the top card of that player's library and exile it face down. You may cast that card for as long as it remains exiled."),
    )
}
