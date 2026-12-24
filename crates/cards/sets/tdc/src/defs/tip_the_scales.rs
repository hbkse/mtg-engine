use crate::helpers::*;
use crate::ids::TIP_THE_SCALES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Tip the Scales: Sacrifice a creature. When you do, all creatures get -X/-X until end of turn, where X is the sacrificed creature's toughness.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the sacrificed creature's toughness as it last existed.
    let x = || {
        Amount::Scaled(
            Box::new(Amount::Quantity {
                of: Objects::named("sacrificed"),
                what: Quantity::Toughness,
            }),
            -1,
        )
    };
    CardDefinition::sorcery(TIP_THE_SCALES, "Tip the Scales", "{2}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("sacrificed"),
                    n: 1,
                },
                // Rule 603.12: a reflexive trigger.
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature()),
                        power: x(),
                        toughness: x(),
                    }),
                },
            ),
        ]),
    )
}
