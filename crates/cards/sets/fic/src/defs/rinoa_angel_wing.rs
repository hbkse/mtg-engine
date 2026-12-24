use crate::helpers::*;
use crate::ids::RINOA_ANGEL_WING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rinoa, Angel Wing: At the beginning of combat on your turn, creatures you control with flying get +1/+1 and gain vigilance until end of turn.
// Whenever one or more attacking creatures you control die, you may return one of them to the battlefield tapped under its owner's control with a flying counter on it. Do this only once each turn.
pub fn card() -> CardDefinition {
    let flyers = || Objects::Matching(creatures_you_control().with_keyword(Keyword::Flying));
    CardDefinition::creature(
        RINOA_ANGEL_WING,
        "Rinoa, Angel Wing",
        "{2}{W}",
        &["Human", "Rebel", "Warlock"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: flyers(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
                Effect::gain_keyword(flyers(), Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, creatures you control with flying get +1/+1 and gain vigilance until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for the creatures that died together, Rinoa
            // among them (603.10a).
            Trigger::OneOrMore(EventFilter::dies(creatures_you_control().attacking())),
            vec![],
            Effect::seq(vec![
                // "You may return one of them": one, or none.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().among(Objects::named("them")),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }
                .named("chosen"),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Aggregate {
                            over: Objects::named("chosen"),
                            what: Aggregate::Count,
                        },
                        n: 1,
                    },
                    Effect::seq(vec![
                        // Rule 603.2h: only when it's done.
                        Effect::DoneOnceThisTurn,
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![(named("flying"), Amount::Fixed(1))],
                        },
                    ]),
                ),
            ]),
        )
        .do_only_once_each_turn()
        .with_text("Whenever one or more attacking creatures you control die, you may return one of them to the battlefield tapped under its owner's control with a flying counter on it. Do this only once each turn."),
    )
}
