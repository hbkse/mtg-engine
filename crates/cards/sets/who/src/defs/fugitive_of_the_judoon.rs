use crate::helpers::*;
use crate::ids::FUGITIVE_OF_THE_JUDOON;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Fugitive of the Judoon: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 white Human creature token with ward {2} and a 4/4 white Alien Rhino creature token.
// II — Investigate.
// III — You may exile a Human you control and an artifact you control. If you do, search your library for a Doctor card, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let mine = || ObjectFilter::permanent().you_control();
    let human = || mine().subtype("Human");
    let artifact = || mine().with_type(CardType::Artifact);
    let either = || mine().any_of(vec![human(), artifact()]);
    CardDefinition::saga(FUGITIVE_OF_THE_JUDOON, "Fugitive of the Judoon", "{4}{G}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("who", token_ids::HUMAN_1_1_WHITE_WARD_2), 1),
                Effect::create_tokens(token("who", token_ids::ALIEN_RHINO), 1),
            ]),
        )
        .with_text("I — Create a 1/1 white Human creature token with ward {2} and a 4/4 white Alien Rhino creature token."),
    )
    .with_ability(
        Ability::chapter(&[2], vec![], Effect::investigate()).with_text("II — Investigate."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Perform {
                    // Two permanents: an artifact Human is one or the other.
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            chooser: PlayerRef::Controller,
                            filter: either(),
                            count: Amount::Fixed(2),
                            add_to_chosen: false,
                            per_type: false,
                            up_to: false,
                            together: vec![Together::EachMatchesADifferent(vec![
                                human(),
                                artifact(),
                            ])],
                        }
                        .named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                    ])),
                    payable: Some(Condition::All(vec![
                        control_at_least(human(), 1),
                        control_at_least(artifact(), 1),
                        control_at_least(either(), 2),
                    ])),
                },
                then: Some(Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().subtype("Doctor"),
                    1,
                    CardDestination::Battlefield,
                ))),
                otherwise: None,
            },
        )
        .with_text("III — You may exile a Human you control and an artifact you control. If you do, search your library for a Doctor card, put it onto the battlefield, then shuffle."),
    )
}
