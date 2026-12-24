use crate::helpers::*;
use crate::ids::ANZRAGS_RAMPAGE;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::state::{ContinuousEffectKind, DelayedAt};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Anzrag's Rampage: Destroy all artifacts you don't control, then exile the top X cards of your library, where X is the number of artifacts that were put into graveyards from the battlefield this turn. You may put a creature card exiled this way onto the battlefield. It gains haste. Return it to your hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let creature_card = || {
        ObjectFilter::card_in_exile()
            .with_type(CardType::Creature)
            .among(Objects::named("taken"))
    };
    CardDefinition::sorcery(ANZRAGS_RAMPAGE, "Anzrag's Rampage", "{3}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .opponent_controls(),
            )),
            // Rule 701.13a: X as it resolves, counting the artifacts just
            // destroyed too.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(Amount::CountEvents {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Battlefield)
                        .to(FilterZone::Graveyard)
                        .object(
                            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                        ),
                    window: Window::ThisTurn,
                }),
                filter: ObjectFilter::card_in_library(),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::Exile,
                rest: RestDestination::Exile,
                together: vec![],
            }
            .named("taken"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(creature_card()),
                    n: 1,
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, creature_card(), 1)
                            .named("chosen"),
                        Effect::PutOntoBattlefield {
                            what: Objects::named("chosen"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }
                        .named("entered"),
                        // "It gains haste": for as long as it stays on the
                        // battlefield, not until end of turn.
                        Effect::Continuous {
                            what: Objects::named("entered"),
                            kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(
                                Haste,
                            ))),
                            until_end_of_turn: false,
                        },
                        // Rule 603.7c: the delayed trigger follows the
                        // permanent that was put onto the battlefield.
                        Effect::Delayed {
                            at: DelayedAt::NextEndStep,
                            effect: Box::new(Effect::ReturnToHand(Objects::named("entered"))),
                            targets: vec![],
                            this_turn: false,
                        },
                    ])),
                },
            ),
        ]),
    )
}
