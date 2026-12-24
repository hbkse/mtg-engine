use crate::helpers::*;
use crate::ids::TONY_STARK_THE_INVINCIBLE_IRON_MAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Tony Stark: {1}, {T}: Look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
// {4}{U}{R}: Transform Tony Stark. Activate only as a sorcery.
// // The Invincible Iron Man: Flying, haste
// At the beginning of combat on your turn, you may put an artifact card from your hand onto the battlefield. If it's an Equipment, attach it to The Invincible Iron Man.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TONY_STARK_THE_INVINCIBLE_IRON_MAN,
        "Tony Stark",
        "{1}{U}",
        &["Human", "Artificer", "Hero"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("{1}, {T}: Look at the top four cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(transform_ability(
        "{4}{U}{R}",
        "{4}{U}{R}: Transform Tony Stark. Activate only as a sorcery.",
    ))
    .with_modal_back_face(
        CardDefinition::creature(
            TONY_STARK_THE_INVINCIBLE_IRON_MAN,
            "The Invincible Iron Man",
            "{4}{U}{R}",
            &["Human", "Hero"],
            5,
            5,
        )
        .also_type(Artifact)
        .legendary()
        .with_keywords(&[Flying, Haste])
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand().with_type(Artifact),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    // Rule 701.3a: only an Equipment can be attached to
                    // a creature this way.
                    Effect::If {
                        condition: Condition::Matches {
                            what: Objects::named("taken"),
                            filter: ObjectFilter::permanent().subtype("Equipment"),
                        },
                        then: Box::new(Effect::Attach {
                            what: Objects::named("taken"),
                            to: Objects::This,
                        }),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("At the beginning of combat on your turn, you may put an artifact card from your hand onto the battlefield. If it's an Equipment, attach it to The Invincible Iron Man."),
        ),
    )
}
