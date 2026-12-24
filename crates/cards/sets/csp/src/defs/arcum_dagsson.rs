use crate::ids::ARCUM_DAGSSON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arcum Dagsson: {T}: Target artifact creature's controller sacrifices it. That player may search their library for a noncreature artifact card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCUM_DAGSSON,
        "Arcum Dagsson",
        "{3}{U}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with(mtg_engine_core::target::Predicate::Type(vec![
                    CardType::Artifact,
                ])),
            )],
            Effect::seq(vec![
                Effect::its_controller_sacrifices(Objects::Target(0)),
                // Rule 701.23a: that player searches their own library.
                Effect::ForEachPlayer {
                    players: PlayerRef::ControllerOfTarget(0),
                    effect: Box::new(Effect::Optional {
                        effect: Box::new(Effect::search_library(
                            ObjectFilter::card_in_library()
                                .with_type(CardType::Artifact)
                                .not_type(CardType::Creature),
                            1,
                            CardDestination::Battlefield,
                        )),
                    }),
                },
            ]),
        )
        .with_text("{T}: Target artifact creature's controller sacrifices it. That player may search their library for a noncreature artifact card, put it onto the battlefield, then shuffle."),
    )
}
