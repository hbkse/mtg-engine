use crate::ids::AMALIA_BENAVIDES_AGUIRRE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Amalia Benavides Aguirre: Ward—Pay 3 life.
// Whenever you gain life, Amalia Benavides Aguirre explores. Then destroy all other creatures if its power is exactly 20. (To have this creature explore, reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMALIA_BENAVIDES_AGUIRRE,
        "Amalia Benavides Aguirre",
        "{W}{B}",
        &["Vampire", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Life {
            amount: Amount::Fixed(3),
        },
        "Pay 3 life.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::seq(vec![
                Effect::explore(),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                        n: 20,
                    },
                    Effect::Destroy(Objects::Matching(ObjectFilter::creature().other())),
                ),
            ]),
        )
        .with_text("Whenever you gain life, Amalia Benavides Aguirre explores. Then destroy all other creatures if its power is exactly 20."),
    )
}
