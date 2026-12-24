use crate::helpers::*;
use crate::ids::IMMORTAL_OBLIGATION;
use mtg_engine_core::ability::{Restriction, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Immortal Obligation: Return target creature card from an opponent's graveyard to the battlefield under their control with a duty counter on it. For as long as that creature has a duty counter on it, it is goaded, can't attack you or a permanent you control, and can't block creatures you control.
pub fn card() -> CardDefinition {
    let it = || Objects::named("entered");
    CardDefinition::instant(IMMORTAL_OBLIGATION, "Immortal Obligation", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(CardType::Creature)
                .opponent_controls(),
        )],
        Effect::seq(vec![
            // The graveyard is its owner's (400.3): "their control".
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(named("duty"), Amount::Fixed(1))],
            }
            .named("entered"),
            // Rule 611.2b.
            Effect::goaded_for(it(), |goaded| Effect::ForAsLongAs {
                condition: ForAsLongAs::Matches {
                    what: it(),
                    filter: ObjectFilter::permanent().with_counter(named("duty")),
                },
                effect: Box::new(Effect::seq(vec![
                    goaded,
                    // The permanents that can be attacked are planeswalkers,
                    // and battles, which their protector's opponents attack
                    // (310.9b), never one of yours in a two-player game.
                    Effect::restrict(
                        it(),
                        Restriction::CantAttackPlayer {
                            who: Who::You,
                            or_planeswalkers: true,
                        },
                    ),
                    Effect::restrict(
                        it(),
                        Restriction::CantBlockCreatures(creatures_you_control()),
                    ),
                ])),
            }),
        ]),
    )
}
