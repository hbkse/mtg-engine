use crate::helpers::*;
use crate::ids::ESHKI_TEMURS_ROAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Eshki, Temur's Roar: Whenever you cast a creature spell, put a +1/+1 counter on Eshki. If that spell's power is 4 or greater, draw a card. If that spell's power is 6 or greater, Eshki deals damage equal to Eshki's power to each opponent.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the spell's power as it last existed if it left the stack.
    let power_at_least = |n| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::Triggering,
            what: Quantity::Power,
        },
        n,
    };
    CardDefinition::creature(ESHKI_TEMURS_ROAR, "Eshki, Temur's Roar", "{G}{U}{R}", &["Human", "Warrior"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::when(power_at_least(4), Effect::draw(1)),
                    Effect::when(
                        power_at_least(6),
                        deals_its(
                            Objects::This,
                            DamageTo::Players(PlayerRef::EachOpponent),
                            Quantity::Power,
                        ),
                    ),
                ]),
            )
            .with_text("Whenever you cast a creature spell, put a +1/+1 counter on Eshki. If that spell's power is 4 or greater, draw a card. If that spell's power is 6 or greater, Eshki deals damage equal to Eshki's power to each opponent."),
        )
}
