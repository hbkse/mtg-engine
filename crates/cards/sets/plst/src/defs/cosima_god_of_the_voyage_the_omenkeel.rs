use crate::ids::COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef, Quantity,
};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Cosima, God of the Voyage: At the beginning of your upkeep, you may exile Cosima. If you do, it gains "Whenever a land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of voyage counters on it."
// // The Omenkeel: Whenever a Vehicle you control deals combat damage to a player, that player exiles that many cards from the top of their library. You may play lands from among those cards for as long as they remain exiled.
// Crew 1
pub fn card() -> CardDefinition {
    let voyage = || CounterKind::Named("voyage".into());
    // X: the voyage counters on it, as it last existed in exile (608.2h).
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(voyage()),
    };
    // Rule 113.6b: works only while the card is exiled; "if Cosima is
    // exiled" is an intervening if (603.4).
    let in_exile = Ability::triggered_in_exile(
        Trigger::enters(ObjectFilter::permanent().with_type(CardType::Land).you_control()),
        Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_exile(),
        }),
        vec![],
        // "You may [A]. If you don't, [B]": its controller chooses which.
        Effect::ChoiceOf(vec![
            Effect::PutCounters {
                on: Objects::This,
                counter: voyage(),
                count: Amount::Fixed(1),
            },
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::This,
                    owner_controls: true,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, x())],
                    under: None,
                    attached_to: None,
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: x(),
                },
            ]),
        ]),
    )
    .with_text("Whenever a land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of voyage counters on it.");
    CardDefinition::creature(
        COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL,
        "Cosima, God of the Voyage",
        "{2}{U}",
        &["God"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // "It": the card in exile (rule 400.7: a new object),
                    // for as long as it stays there.
                    Effect::Continuous {
                        what: Objects::named("exiled"),
                        kind: ContinuousEffectKind::GainAbility(Box::new(in_exile)),
                        until_end_of_turn: false,
                    },
                ])),
            },
        )
        .with_text("At the beginning of your upkeep, you may exile Cosima. If you do, it gains \"Whenever a land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards, where X is the number of voyage counters on it.\""),
    )
    .with_modal_back_face(
        CardDefinition::artifact(COSIMA_GOD_OF_THE_VOYAGE_THE_OMENKEEL, "The Omenkeel", "{1}{U}")
            .legendary()
            .with_subtypes(&["Vehicle"])
            .with_pt(3, 3)
            .with_ability(
                Ability::triggered(
                    Trigger::deals_damage(
                        ObjectFilter::permanent().you_control().subtype("Vehicle"),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                    vec![],
                    Effect::seq(vec![
                        Effect::exile(Objects::TopOfLibrary {
                            of: PlayerRef::Triggering,
                            count: Box::new(Amount::EventAmount),
                        }).named("exiled"),
                        Effect::MayPlay {
                            what: Objects::Matching(
                                ObjectFilter::card_in_exile()
                                    .with_type(CardType::Land)
                                    .among(Objects::named("exiled")),
                            ),
                            choose: None,
                            until: PlayUntil::WhileExiled,
                            free: false,
                            cast_only: false,
                            terms: PlayTerms::default(),
                        },
                    ]),
                )
                .with_text("Whenever a Vehicle you control deals combat damage to a player, that player exiles that many cards from the top of their library. You may play lands from among those cards for as long as they remain exiled."),
            )
            .with_ability(Ability::crew(1)),
    )
}
