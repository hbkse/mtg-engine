use crate::helpers::*;
use crate::ids::ORZHOV_ADVOKIST;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Orzhov Advokist: At the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. If a player does, creatures that player controls can't attack you or planeswalkers you control until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORZHOV_ADVOKIST,
        "Orzhov Advokist",
        "{2}{W}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                // Ruling: you choose, then each other player; the counters are put on
                // all the chosen creatures at once.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayerStartingWithYou,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::creature()
                            .controlled_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::PutCounters {
                    on: Objects::named("chosen"),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                }
                .named("given"),
                // Rule 508.1c: your own creatures can't attack you anyway. Ruling: it
                // covers creatures that arrive later (611.2c).
                Effect::when(
                    one_exists(
                        ObjectFilter::permanent()
                            .opponent_controls()
                            .among(Objects::named("given")),
                    ),
                    Effect::UntilYourNextTurn(Box::new(Effect::restrict(
                        Objects::Matching(opponents_creatures()),
                        Restriction::cant_attack_player_or_planeswalkers(Who::You),
                    ))),
                ),
            ]),
        )
        .with_text(
            "At the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. If a player does, creatures that player controls can't attack you or planeswalkers you control until your next turn.",
        ),
    )
}
