use crate::helpers::*;
use crate::ids::ELESH_NORN_THE_ARGENT_ETCHINGS;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elesh Norn: Vigilance
// Whenever a source an opponent controls deals damage to you or a permanent you control, that source's controller loses 2 life unless they pay {1}.
// {2}{W}, Sacrifice three other creatures: Exile Elesh Norn, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery.
// // The Argent Etchings: (As this Saga enters and after your draw step, add a lore counter.)
// I — Incubate 2 five times, then transform all Incubator tokens you control.
// II — Creatures you control get +1/+1 and gain double strike until end of turn.
// III — Destroy all other permanents except for artifacts, lands, and Phyrexians. Exile this Saga, then return it to the battlefield (front face up).
pub fn card() -> CardDefinition {
    let text = "Whenever a source an opponent controls deals damage to you or a permanent you control, that source's controller loses 2 life unless they pay {1}.";
    let opponents_source = || ObjectFilter::in_zone(FilterZone::Any).opponent_controls();
    // "That source's controller loses 2 life unless they pay {1}".
    let pay_or_lose = |source: That| Effect::PayOrElse {
        payer: PlayerRef::ControllerOf(source),
        cost: ResolutionCost::Mana {
            mana: cost("{1}"),
            life: 0,
        },
        then: None,
        otherwise: Some(Box::new(lose(2, PlayerRef::ControllerOf(source)))),
    };
    CardDefinition::creature(
        ELESH_NORN_THE_ARGENT_ETCHINGS,
        "Elesh Norn",
        "{2}{W}{W}",
        &["Phyrexian", "Praetor"],
        3,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    // Rule 603.2c: once per damaged object and source. A damaged permanent
    // is what the event was about, its source the other object.
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(opponents_source(), None, DamageRecipient::Player(Who::You)),
            vec![],
            pay_or_lose(That::Triggering),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::DamageDealt)
                    .source(opponents_source())
                    .object(ObjectFilter::permanent().you_control()),
            ),
            vec![],
            pay_or_lose(That::TriggeringOther),
        )
        .with_text(text),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{2}{W}"),
                Cost::sacrifice_permanents(creatures_you_control().other(), 3, vec![]),
            ],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::put_onto_battlefield_transformed(
                    Objects::named("exiled"),
                    PlayerRef::OwnerOfThis,
                    None,
                ),
            ]),
        )
        .with_text("{2}{W}, Sacrifice three other creatures: Exile Elesh Norn, then return it to the battlefield transformed under its owner's control. Activate only as a sorcery."),
    )
    .with_back_face(
        CardDefinition::saga(
            ELESH_NORN_THE_ARGENT_ETCHINGS,
            "The Argent Etchings",
            "",
        )
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Repeat {
                        times: Amount::Fixed(5),
                        effect: Box::new(Effect::incubate(Amount::Fixed(2))),
                    },
                    Effect::Transform(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Incubator")
                            .token(true)
                            .you_control(),
                    )),
                ]),
            )
            .with_text("I — Incubate 2 five times, then transform all Incubator tokens you control."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::seq(vec![
                    // Rule 611.2c: the creatures are fixed as it resolves.
                    Effect::Pump {
                        what: Objects::Matching(creatures_you_control()),
                        power: Amount::Fixed(1),
                        toughness: Amount::Fixed(1),
                    },
                    Effect::until_end_of_turn(
                        Objects::Matching(creatures_you_control()),
                        ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                            Keyword::DoubleStrike,
                        ))),
                    ),
                ]),
            )
            .with_text("II — Creatures you control get +1/+1 and gain double strike until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent()
                            .other()
                            .not_type(CardType::Artifact)
                            .not_type(CardType::Land)
                            .not_subtype("Phyrexian"),
                    )),
                    // Rule 712.11: it returns front face up.
                    Effect::exile(Objects::This).named("exiled"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    },
                ]),
            )
            .with_text("III — Destroy all other permanents except for artifacts, lands, and Phyrexians. Exile this Saga, then return it to the battlefield (front face up)."),
        ),
    )
}
