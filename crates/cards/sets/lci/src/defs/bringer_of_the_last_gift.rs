use crate::ids::BRINGER_OF_THE_LAST_GIFT;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bringer of the Last Gift: Flying
// When this creature enters, if you cast it, each player sacrifices all other creatures they control. Then each player returns all creature cards from their graveyard that weren't put there this way to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINGER_OF_THE_LAST_GIFT,
        "Bringer of the Last Gift",
        "{6}{B}{B}",
        &["Vampire", "Demon"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::seq(vec![
                // Rule 701.21a: each player sacrifices their own.
                Effect::sacrifice_by(Objects::Matching(ObjectFilter::creature().other()), PlayerRef::EachPlayer).named("sacrificed"),
                // The cards just sacrificed don't come back;
                // each returns under its owner's control (110.2).
                // Rule 608.2c: each player puts their own.
Effect::performed_by(PlayerRef::EachPlayer, Effect::PutOntoBattlefield {
                    what: Objects::Matching(
                        ObjectFilter::card_in_graveyard()
                            .for_any_player()
                            .with_type(CardType::Creature)
                            .other_than(Objects::named("sacrificed")),
                    ),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                }),
            ]),
        )
        .with_text("When this creature enters, if you cast it, each player sacrifices all other creatures they control. Then each player returns all creature cards from their graveyard that weren't put there this way to the battlefield."),
    )
}
