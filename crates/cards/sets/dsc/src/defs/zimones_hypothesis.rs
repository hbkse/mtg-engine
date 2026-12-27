use crate::helpers::*;
use crate::ids::ZIMONES_HYPOTHESIS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Zimone's Hypothesis: You may put a +1/+1 counter on a creature. Then choose odd or even. Return each creature with power of the chosen quality to its owner's hand. (Zero is even.)
pub fn card() -> CardDefinition {
    let is_odd = || {
        Condition::AmountIsOdd(Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::Power,
        })
    };
    let return_each = |condition| {
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::creature().amount_for_it_at_least(
                Amount::IfElse {
                    condition: Box::new(condition),
                    then: Box::new(Amount::Fixed(1)),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
                1,
            ),
        ))
    };
    CardDefinition::instant(ZIMONES_HYPOTHESIS, "Zimone's Hypothesis", "{3}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            plus_one_counter(Objects::named("chosen")),
            // Rule 608.2d: chosen as it resolves, after the counter.
            Effect::ChoiceOf(vec![
                return_each(is_odd()).worded("Odd"),
                return_each(Condition::Not(Box::new(is_odd()))).worded("Even"),
            ]),
        ]),
    )
}
