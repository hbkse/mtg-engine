use crate::helpers::*;
use crate::ids::HAWKEYE_MASTER_MARKSMAN;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hawkeye, Master Marksman: Reach, first strike
// Trick Arrows — Whenever Hawkeye becomes tapped, you may pay {1} up to three times. When you do, choose up to that many —
// • Net — Target creature can't block this turn.
// • Explosive — Hawkeye deals 2 damage to target player.
// • Boomerang — Discard a card, then draw a card.
pub fn card() -> CardDefinition {
    // Rules 603.12 / 603.12a: paying {1} one, two or three times (the same
    // as paying {1}, {2} or {3} once) triggers the reflexive ability once,
    // with up to that many modes (700.2d).
    let arrows = |times: i32| {
        Effect::reflexive_modal(
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::restrict(Objects::Target(0), Restriction::CantBlock),
                ),
                (vec![TargetSpec::player()], Effect::damage(2, 0)),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Controller,
                            count: Some(Amount::Fixed(1)),
                        },
                        Effect::draw(1),
                    ]),
                ),
            ],
            Amount::Fixed(times),
            true,
        )
    };
    let pay = |times: i32| Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: cost(&format!("{{{times}}}")),
            life: 0,
        },
        then: Some(Box::new(arrows(times))),
        otherwise: None,
    };
    CardDefinition::creature(
        HAWKEYE_MASTER_MARKSMAN,
        "Hawkeye, Master Marksman",
        "{1}{R}",
        &["Human", "Archer", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            // "You may pay {1} up to three times": not at all, once, twice
            // or three times.
            Effect::ChoiceOf(vec![Effect::seq(vec![]), pay(1), pay(2), pay(3)]),
        )
        .with_text("Trick Arrows — Whenever Hawkeye becomes tapped, you may pay {1} up to three times. When you do, choose up to that many —\n• Net — Target creature can't block this turn.\n• Explosive — Hawkeye deals 2 damage to target player.\n• Boomerang — Discard a card, then draw a card."),
    )
}
