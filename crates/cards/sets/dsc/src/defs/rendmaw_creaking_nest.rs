use crate::helpers::token;
use crate::ids::RENDMAW_CREAKING_NEST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Rendmaw, Creaking Nest: Reach, menace
// When Rendmaw enters and whenever you play a card with two or more card types, each player creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest of the game. (They attack each combat if able and attack a player other than you if able.)
pub fn card() -> CardDefinition {
    // Rule 205.2a: the card types of the land or spell itself.
    let two_types = |what: ObjectFilter| {
        what.amount_for_it_at_least(
            Amount::Aggregate {
                over: Objects::Affected,
                what: Aggregate::DistinctCardTypes,
            },
            2,
        )
    };
    CardDefinition::creature(
        RENDMAW_CREAKING_NEST,
        "Rendmaw, Creaking Nest",
        "{3}{B}{G}",
        &["Scarecrow"],
        5,
        5,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Reach, Keyword::Menace])
    .with_ability(
        Ability::triggered(
            // Rules 305.1 / 601 / 108.2: playing a card is playing a land
            // or casting a spell that is one (not a copy of a card).
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::casts(
                    Who::You,
                    two_types(ObjectFilter::spell().represented_by_card()),
                ),
                Trigger::On(
                    EventFilter::new(EventKind::LandPlayed)
                        .by(Who::You)
                        .object(two_types(ObjectFilter::permanent())),
                ),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens_for(
                    PlayerRef::EachPlayer,
                    token("dsc", token_ids::BIRD_2_2_BLACK),
                    Amount::Fixed(1),
                )
                .tokens_tapped()
                .named("created"),
                Effect::goaded_for(
                    Objects::named("created"),
                    Effect::for_the_rest_of_the_game,
                ),
            ]),
        )
        .with_text("When Rendmaw enters and whenever you play a card with two or more card types, each player creates a tapped 2/2 black Bird creature token with flying. The tokens are goaded for the rest of the game."),
    )
}
