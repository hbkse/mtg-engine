use crate::helpers::*;
use crate::ids::WALL_OF_MOURNING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wall of Mourning: Defender
// When this creature enters, exile a card from the top of your library face down for each opponent you have.
// Coven — At the beginning of your end step, if you control three or more creatures with different powers, put a card exiled with this creature into its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_MOURNING,
        "Wall of Mourning",
        "{1}{W}",
        &["Wall"],
        0,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::when_enters(Effect::ExileFaceDownWithSource(Objects::TopOfLibrary {
            of: PlayerRef::Controller,
            count: Box::new(Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            }),
        }))
        .with_text("When this creature enters, exile a card from the top of your library face down for each opponent you have."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            coven(),
            vec![],
            Effect::seq(vec![
                // Nobody may look at them, so it's chosen at random (rule 406.3).
                Effect::ChooseAtRandom {
                    among: Objects::ExiledWithThis,
                    filter: ObjectFilter::in_zone(FilterZone::Any),
                    count: 1,
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text("Coven — At the beginning of your end step, if you control three or more creatures with different powers, put a card exiled with this creature into its owner's hand."),
    )
}
