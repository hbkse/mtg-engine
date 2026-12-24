use crate::helpers::*;
use crate::ids::NETTLING_NUISANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Nettling Nuisance: Flying
// Whenever one or more Faeries you control deal combat damage to a player, that player creates a 4/2 red Pirate creature token with "This token can't block." The token is goaded for the rest of the game. (It attacks each combat if able and attacks a player other than you if able.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NETTLING_NUISANCE,
        "Nettling Nuisance",
        "{2}{B}",
        &["Faerie", "Rogue"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Faerie").you_control()),
            ),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::Triggering,
                    token("woc", token_ids::PIRATE_4_2_RED),
                    Amount::Fixed(1),
                )
                .named("created"),
                Effect::goaded_for(Objects::named("created"), Effect::for_the_rest_of_the_game),
            ]),
        )
        .with_text("Whenever one or more Faeries you control deal combat damage to a player, that player creates a 4/2 red Pirate creature token with \"This token can't block.\" The token is goaded for the rest of the game."),
    )
}
