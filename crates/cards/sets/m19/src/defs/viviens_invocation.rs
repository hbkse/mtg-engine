use crate::helpers::*;
use crate::ids::VIVIENS_INVOCATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vivien's Invocation: Look at the top seven cards of your library. You may put a creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order. When a creature is put onto the battlefield this way, it deals damage equal to its power to target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VIVIENS_INVOCATION, "Vivien's Invocation", "{5}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(7),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            }
            .named("taken"),
            // Rule 603.12: a reflexive trigger; the creature put there
            // rides into it as the last moved object.
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature())],
                    effect: Box::new(Effect::DealDamage {
                        from: Objects::named("taken"),
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::named("taken"),
                            what: Quantity::Power,
                        },
                    }),
                },
            ),
        ]),
    )
}
